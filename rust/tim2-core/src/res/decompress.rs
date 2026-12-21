use super::volume::read_u32_le;

/// Decompress a Dynamix packed stream (header: `method: u8`, `uncompressed_size: u32`).
/// Ported from `src/video/packio.asm` and `src/video/lzw.asm`.
pub fn decompress_stream(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 5 {
        return Err("Compressed stream header too short".into());
    }
    let method = data[0];
    let out_len = read_u32_le(data, 1).unwrap() as usize;
    let src = &data[5..];
    match method {
        0 => Ok(src[..src.len().min(out_len)].to_vec()),
        1 => unpack_runs(src, out_len),
        2 => decode_lzw(src, out_len),
        3 => decode_lzh(src, out_len),
        other => Err(format!("Unsupported compression method: {}", other)),
    }
}

/// Method 1: bit 7 set => repeat next byte `(cmd & 0x7F)` times;
/// bit 7 clear => copy `(cmd & 0x7F)` literal bytes.
pub fn unpack_runs(src: &[u8], out_len: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(out_len);
    let mut pos = 0usize;
    while pos < src.len() && out.len() < out_len {
        let cmd = src[pos];
        pos += 1;
        let count = (cmd & 0x7F) as usize;
        if (cmd & 0x80) != 0 {
            if pos >= src.len() {
                break;
            }
            let val = src[pos];
            pos += 1;
            let take = count.min(out_len - out.len());
            out.resize(out.len() + take, val);
        } else {
            let take = count.min(src.len() - pos).min(out_len - out.len());
            out.extend_from_slice(&src[pos..pos + take]);
            pos += count.min(src.len() - pos);
        }
    }
    Ok(out)
}

/// Method 2: Dynamix variable-width LSB-first 9..12-bit LZW.
/// Faithfully matches `src/video/lzw.asm`:
/// - Initial width = 9, mask = 0x1FF, next_code = 0x101
/// - Code 0x100 is clear code (resets next_code = 0x101, width = 9, mask = 0x1FF)
/// - Width bumps when `next_code > mask` (at 12 bits `mask = 0x1000`)
/// - After each clear or width change, input aligns to the next width-byte refill chunk
///   (the original `refill_stream(width, buf)` reads `width` bytes per block; `bits = n*8 - (width-1)`).
pub fn decode_lzw(src: &[u8], out_len: usize) -> Result<Vec<u8>, String> {
    let mut prefix = [0u16; 4096];
    let mut suffix = [0u8; 4096];
    for i in 0..256 {
        suffix[i] = i as u8;
    }

    let mut width: usize = 9;
    let mut mask: usize = (1 << width) - 1; // 0x1FF
    let mut next_code: usize = 0x101;
    let mut clear_pending = false;

    let mut src_pos: usize = 0;
    let mut bit_buf = [0u8; 16];
    let mut bit_index: usize = 0;
    let mut bits_avail: usize = 0;

    let mut next_lzw_code = |width: &mut usize,
                             mask: &mut usize,
                             next_code: usize,
                             clear_pending: &mut bool|
     -> Option<u16> {
        let need_refill = if next_code > *mask {
            *width += 1;
            *mask = if *width == 12 {
                0x1000
            } else {
                (1 << *width) - 1
            };
            if *clear_pending {
                *width = 9;
                *mask = 0x1FF;
                *clear_pending = false;
            }
            true
        } else if *clear_pending {
            *width = 9;
            *mask = 0x1FF;
            *clear_pending = false;
            true
        } else {
            bit_index >= bits_avail
        };

        if need_refill {
            let take = (*width).min(src.len().saturating_sub(src_pos));
            if take == 0 {
                bits_avail = 0;
                return None;
            }
            bit_buf[..take].copy_from_slice(&src[src_pos..src_pos + take]);
            for b in &mut bit_buf[take..16] {
                *b = 0;
            }
            src_pos += take;
            bit_index = 0;
            if take * 8 < *width {
                bits_avail = 0;
                return None;
            }
            bits_avail = take * 8 - (*width - 1);
        }

        // Read `width` LSB-first bits from `bit_buf` starting at `bit_index`.
        let byte_off = bit_index >> 3;
        let bit_off = bit_index & 7;
        bit_index += *width;
        let mut val: u32 = (bit_buf[byte_off] as u32) >> bit_off;
        let mut filled = 8 - bit_off;
        let mut cur = byte_off + 1;
        while filled < *width {
            val |= (bit_buf.get(cur).copied().unwrap_or(0) as u32) << filled;
            filled += 8;
            cur += 1;
        }
        Some((val & ((1u32 << *width) - 1)) as u16)
    };

    let mut out = Vec::with_capacity(out_len);
    let mut stack = [0u8; 4096];

    let first_code = match next_lzw_code(&mut width, &mut mask, next_code, &mut clear_pending) {
        Some(c) => c,
        None => return Ok(out),
    };
    let mut prev_code = first_code;
    let mut first_char = first_code as u8;
    if out.len() < out_len {
        out.push(first_char);
    }

    while out.len() < out_len {
        let mut code = match next_lzw_code(&mut width, &mut mask, next_code, &mut clear_pending) {
            Some(c) => c,
            None => break,
        };
        if code == 0x100 {
            clear_pending = true;
            // Matches src/video/lzw.asm lines 162-165 (`v_lzw_next = 0x100`):
            // the trailing dictionary insert writes into slot 0x100 and advances to 0x101.
            next_code = 0x100;
            code = match next_lzw_code(&mut width, &mut mask, next_code, &mut clear_pending) {
                Some(c) => c,
                None => break,
            };
        }

        let in_code = code;
        let mut sp = 0usize;
        if (code as usize) >= next_code {
            stack[sp] = first_char;
            sp += 1;
            code = prev_code;
        }
        while code >= 0x100 {
            if sp >= stack.len() {
                break;
            }
            stack[sp] = suffix[code as usize];
            sp += 1;
            code = prefix[code as usize];
        }
        first_char = suffix[code as usize];
        stack[sp] = first_char;
        sp += 1;

        while sp > 0 && out.len() < out_len {
            sp -= 1;
            out.push(stack[sp]);
        }

        if next_code < 4096 {
            prefix[next_code] = prev_code;
            suffix[next_code] = first_char;
            next_code += 1;
        }
        prev_code = in_code;
    }

    Ok(out)
}

/// Method 3: LZHUF adaptive Huffman + 4096-byte sliding window LZSS.
/// Ported from `src/video/lzh.asm` (`_init_lzh_reader`, `_decompress_lzh`,
/// `init_huffman`, `halve_frequencies`, `decode_symbol`, `decode_distance`).
pub fn decode_lzh(src: &[u8], out_len: usize) -> Result<Vec<u8>, String> {
    const N: usize = 4096;
    const F: usize = 60;
    const THRESHOLD: usize = 2;
    const N_CHAR: usize = 256 - THRESHOLD + F; // 314 = 0x13a
    const T: usize = N_CHAR * 2 - 1; // 627 = 0x273
    const R: usize = T - 1; // 626 = 0x272
    const MAX_FREQ: u16 = 0x8000;

    // Exact tables from `src/gfxdata.asm:52-60`.
    let mut d_code = [0u8; 256];
    let mut d_len = [0u8; 256];
    let runs: &[(usize, usize, u8)] = &[
        (1, 32, 3),
        (3, 16, 4),
        (8, 8, 5),
        (12, 4, 6),
        (24, 2, 7),
        (16, 1, 8),
    ];
    let mut pos = 0usize;
    let mut val = 0u8;
    for &(groups, span, bits) in runs {
        for _ in 0..groups {
            for _ in 0..span {
                if pos < 256 {
                    d_code[pos] = val;
                    d_len[pos] = bits;
                    pos += 1;
                }
            }
            val = val.wrapping_add(1);
        }
    }

    // Adaptive Huffman tree (`init_huffman`).
    let mut freq = [0u16; T + 1];
    let mut prnt = [0u16; T + N_CHAR];
    let mut son = [0u16; T];

    for i in 0..N_CHAR {
        freq[i] = 1;
        son[i] = (i + T) as u16;
        prnt[i + T] = i as u16;
    }
    let mut i = 0usize;
    let mut j = N_CHAR;
    while j <= R {
        freq[j] = freq[i] + freq[i + 1];
        son[j] = i as u16;
        prnt[i] = j as u16;
        prnt[i + 1] = j as u16;
        i += 2;
        j += 1;
    }
    freq[T] = 0xFFFF;
    prnt[R] = 0;

    // MSB-first bit reader matching `lzh.asm:read_bit` / `read_bits`.
    let mut src_pos = 0usize;
    let mut bit_buf: u16 = 0;
    let mut bit_cnt: u8 = 0;

    let read_bit = |src_pos: &mut usize, bit_buf: &mut u16, bit_cnt: &mut u8| -> Option<u16> {
        if *bit_cnt == 0 {
            let b = *src.get(*src_pos)?;
            *src_pos += 1;
            *bit_buf = (b as u16) << 8;
            *bit_cnt = 8;
        }
        let bit = (*bit_buf >> 15) & 1;
        *bit_buf <<= 1;
        *bit_cnt -= 1;
        Some(bit)
    };

    let read_byte = |src_pos: &mut usize, bit_buf: &mut u16, bit_cnt: &mut u8| -> Option<u8> {
        while *bit_cnt <= 8 {
            let b = src.get(*src_pos).copied().unwrap_or(0);
            if *src_pos < src.len() {
                *src_pos += 1;
            } else if *bit_cnt == 0 {
                return None;
            }
            *bit_buf |= (b as u16) << (8 - *bit_cnt);
            *bit_cnt = bit_cnt.saturating_add(8);
            if *src_pos >= src.len() && *bit_cnt > 8 {
                break;
            }
        }
        let res = (*bit_buf >> 8) as u8;
        *bit_buf <<= 8;
        *bit_cnt = bit_cnt.saturating_sub(8);
        Some(res)
    };

    let halve = |freq: &mut [u16; T + 1], prnt: &mut [u16; T + N_CHAR], son: &mut [u16; T]| {
        let mut j = 0usize;
        for i in 0..T {
            if son[i] as usize >= T {
                freq[j] = (freq[i] + 1) >> 1;
                son[j] = son[i];
                j += 1;
            }
        }
        let mut i = 0usize;
        let mut j = N_CHAR;
        while j < T {
            let f = freq[i] + freq[i + 1];
            freq[j] = f;
            let mut k = j - 1;
            while k > 0 && f < freq[k] {
                k -= 1;
            }
            if f >= freq[k] {
                k += 1;
            }
            for m in (k..j).rev() {
                freq[m + 1] = freq[m];
                son[m + 1] = son[m];
            }
            freq[k] = f;
            son[k] = i as u16;
            i += 2;
            j += 1;
        }
        for i in 0..T {
            let k = son[i] as usize;
            if k >= T {
                prnt[k] = i as u16;
            } else {
                prnt[k] = i as u16;
                prnt[k + 1] = i as u16;
            }
        }
    };

    let update_tree = |c: usize, freq: &mut [u16; T + 1], prnt: &mut [u16; T + N_CHAR], son: &mut [u16; T]| {
        if freq[R] == MAX_FREQ {
            halve(freq, prnt, son);
        }
        let mut cur = prnt[c + T] as usize;
        loop {
            freq[cur] = freq[cur].saturating_add(1);
            let k = freq[cur];
            let mut l = cur + 1;
            if k > freq[l] {
                while k > freq[l + 1] {
                    l += 1;
                }
                freq[cur] = freq[l];
                freq[l] = k;

                let i = son[cur] as usize;
                prnt[i] = l as u16;
                if i < T {
                    prnt[i + 1] = l as u16;
                }
                let j = son[l] as usize;
                son[l] = i as u16;
                prnt[j] = cur as u16;
                if j < T {
                    prnt[j + 1] = cur as u16;
                }
                son[cur] = j as u16;
                cur = l;
            }
            cur = prnt[cur] as usize;
            if cur == 0 {
                break;
            }
        }
    };

    let mut window = vec![0x20u8; N];
    let mut r = N - F; // 0xFC4
    let mut out = Vec::with_capacity(out_len);

    while out.len() < out_len {
        let mut c = son[R] as usize;
        while c < T {
            let bit = match read_bit(&mut src_pos, &mut bit_buf, &mut bit_cnt) {
                Some(b) => b as usize,
                None => return Ok(out),
            };
            c = son[c + bit] as usize;
        }
        let sym = c - T;
        update_tree(sym, &mut freq, &mut prnt, &mut son);

        if sym < 256 {
            let b = sym as u8;
            out.push(b);
            window[r] = b;
            r = (r + 1) & (N - 1);
        } else {
            let hi = match read_byte(&mut src_pos, &mut bit_buf, &mut bit_cnt) {
                Some(v) => v as usize,
                None => break,
            };
            let mut d = (d_code[hi] as usize) << 6;
            let extra = (d_len[hi] as usize).saturating_sub(2);
            let mut rem = hi;
            for _ in 0..extra {
                let bit = match read_bit(&mut src_pos, &mut bit_buf, &mut bit_cnt) {
                    Some(b) => b as usize,
                    None => break,
                };
                rem = (rem << 1) | bit;
            }
            d |= rem & 0x3F;
            let match_pos = r.wrapping_sub(d + 1) & (N - 1);
            let match_len = sym - 256 + THRESHOLD + 1;
            for k in 0..match_len {
                if out.len() >= out_len {
                    break;
                }
                let b = window[(match_pos + k) & (N - 1)];
                out.push(b);
                window[r] = b;
                r = (r + 1) & (N - 1);
            }
        }
    }

    Ok(out)
}

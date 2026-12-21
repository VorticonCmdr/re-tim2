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

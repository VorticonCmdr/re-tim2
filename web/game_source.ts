// Unified game file source abstraction supporting:
// 1. Server CD Image (.bin/.cue or .iso via HTTP Range ISO9660 reader)
// 2. Server Game Folder (/game/* loose files, no CD audio)
// 3. Local CD Image (user-picked .bin/.cue or .iso File via File.slice ISO9660 reader)
// 4. Local Game Folder (user-picked directory via FileList, no CD audio)

export const KNOWN_LANGUAGES = ["ENGLISH.DAT", "FRENCH.DAT", "GERMAN.DAT", "SPANISH.DAT"] as const;

const CD_SECTOR_SIZE = 2352;
const CD_SECTORS_PER_SEC = 75;
const ISO_SECTOR_DATA = 2048;

export interface ServerSourceInfo {
  hasLooseFiles: boolean;
  availableLooseLanguages: string[];
  hasCdImage: boolean;
  cdBin: string | null;
  cdCue: string | null;
  cdSize: number;
}

export interface GameSource {
  kind: "server-cd" | "server-folder" | "local-cd" | "local-folder";
  label: string;
  hasCdAudio: boolean;
  availableLanguages(): string[];
  readFile(name: string): Promise<Uint8Array>;
  readOptionalFile(name: string): Promise<Uint8Array>;
  readCdTrackPcm?(track: number): Promise<Uint8Array | null>;
}

export interface RangeReader {
  size: number;
  read(start: number, endExclusive: number): Promise<Uint8Array>;
}

export class HttpRangeReader implements RangeReader {
  public readonly url: string;
  public readonly size: number;

  constructor(url: string, size: number) {
    this.url = url;
    this.size = size;
  }

  async read(start: number, endExclusive: number): Promise<Uint8Array> {
    const end = Math.min(endExclusive, this.size) - 1;
    if (start > end) return new Uint8Array(0);
    const resp = await fetch(this.url, {
      headers: { Range: `bytes=${start}-${end}` },
    });
    if (resp.status !== 206 && !resp.ok) {
      throw new Error(`HTTP ${resp.status} reading range ${start}-${end} from ${this.url}`);
    }
    const buf = new Uint8Array(await resp.arrayBuffer());
    if (resp.status === 200 && buf.length > end - start + 1) {
      return buf.subarray(start, end + 1);
    }
    return buf;
  }
}

export class FileRangeReader implements RangeReader {
  public readonly file: File;
  public readonly size: number;

  constructor(file: File) {
    this.file = file;
    this.size = file.size;
  }

  async read(start: number, endExclusive: number): Promise<Uint8Array> {
    const end = Math.min(endExclusive, this.size);
    if (start >= end) return new Uint8Array(0);
    const buf = await this.file.slice(start, end).arrayBuffer();
    return new Uint8Array(buf);
  }
}

export function parseCueText(
  text: string,
  binSize: number
): Map<number, { start: number; end: number }> {
  const totalSectors = Math.floor(binSize / CD_SECTOR_SIZE);
  const raw: { track: number; audio: boolean; sector: number }[] = [];
  let cur: { track: number; audio: boolean } | null = null;
  for (const line of text.split(/\r?\n/)) {
    const parts = line.trim().split(/\s+/);
    if (parts[0]?.toUpperCase() === "TRACK" && parts.length >= 3) {
      cur = { track: Number(parts[1]), audio: parts[2].toUpperCase() === "AUDIO" };
    } else if (parts[0]?.toUpperCase() === "INDEX" && parts[1] === "01" && cur && parts[2]) {
      const [m, s, f] = parts[2].split(":").map(Number);
      const sector = (m * 60 + s) * CD_SECTORS_PER_SEC + f;
      raw.push({ track: cur.track, audio: cur.audio, sector });
      cur = null;
    }
  }
  const map = new Map<number, { start: number; end: number }>();
  for (let i = 0; i < raw.length; i++) {
    const r = raw[i];
    if (!r.audio) continue;
    const endSec = i + 1 < raw.length ? raw[i + 1].sector : totalSectors;
    if (endSec > r.sector) {
      map.set(r.track, {
        start: r.sector * CD_SECTOR_SIZE,
        end: Math.min(endSec, totalSectors) * CD_SECTOR_SIZE - 1,
      });
    }
  }
  return map;
}

interface IsoFileEntry {
  name: string;
  lba: number;
  size: number;
}

export class Iso9660Reader {
  private reader: RangeReader;
  private sectorSize = 2048;
  private dataOffset = 0;
  private rootFiles = new Map<string, IsoFileEntry>();

  private constructor(reader: RangeReader) {
    this.reader = reader;
  }

  public static async open(reader: RangeReader): Promise<Iso9660Reader> {
    const iso = new Iso9660Reader(reader);
    await iso.init();
    return iso;
  }

  private async readSectors(lba: number, count: number): Promise<Uint8Array> {
    if (count <= 0) return new Uint8Array(0);
    const start = lba * this.sectorSize;
    const end = start + count * this.sectorSize;
    const raw = await this.reader.read(start, end);
    if (this.sectorSize === ISO_SECTOR_DATA) {
      return raw;
    }
    const out = new Uint8Array(count * ISO_SECTOR_DATA);
    for (let i = 0; i < count; i++) {
      const srcOff = i * this.sectorSize + this.dataOffset;
      if (srcOff >= raw.length) break;
      const sliceLen = Math.min(ISO_SECTOR_DATA, raw.length - srcOff);
      out.set(raw.subarray(srcOff, srcOff + sliceLen), i * ISO_SECTOR_DATA);
    }
    return out;
  }

  private isCd001(buf: Uint8Array, offset = 0): boolean {
    return (
      buf.length >= offset + 6 &&
      buf[offset] === 1 &&
      buf[offset + 1] === 0x43 && // 'C'
      buf[offset + 2] === 0x44 && // 'D'
      buf[offset + 3] === 0x30 && // '0'
      buf[offset + 4] === 0x30 && // '0'
      buf[offset + 5] === 0x31 // '1'
    );
  }

  private async init(): Promise<void> {
    const probes: Array<{ sectorSize: number; dataOffset: number }> = [
      { sectorSize: 2352, dataOffset: 16 }, // Raw Mode 1
      { sectorSize: 2352, dataOffset: 24 }, // Raw Mode 2 Form 1
      { sectorSize: 2048, dataOffset: 0 }, // Cooked ISO
    ];
    let pvd: Uint8Array | null = null;
    for (const p of probes) {
      const start = 16 * p.sectorSize;
      if (start + p.sectorSize > this.reader.size) continue;
      try {
        const sec = await this.reader.read(start, start + p.sectorSize);
        if (this.isCd001(sec, p.dataOffset)) {
          this.sectorSize = p.sectorSize;
          this.dataOffset = p.dataOffset;
          pvd = sec.subarray(p.dataOffset, p.dataOffset + ISO_SECTOR_DATA);
          break;
        }
      } catch {
        // try next geometry
      }
    }
    if (!pvd) {
      throw new Error("Could not find ISO9660 Primary Volume Descriptor (CD001) in image.");
    }

    const view = new DataView(pvd.buffer, pvd.byteOffset, pvd.byteLength);
    const rootLba = view.getUint32(156 + 2, true);
    const rootLen = view.getUint32(156 + 10, true);
    const rootSectors = Math.max(1, Math.ceil(rootLen / ISO_SECTOR_DATA));
    const dirBuf = await this.readSectors(rootLba, rootSectors);
    const dirView = new DataView(dirBuf.buffer, dirBuf.byteOffset, dirBuf.byteLength);
    const limit = Math.min(rootLen, dirBuf.length);

    let pos = 0;
    while (pos < limit) {
      const recLen = dirBuf[pos];
      if (recLen === 0) {
        pos = (Math.floor(pos / ISO_SECTOR_DATA) + 1) * ISO_SECTOR_DATA;
        continue;
      }
      if (pos + 33 > limit) break;
      const elba = dirView.getUint32(pos + 2, true);
      const elen = dirView.getUint32(pos + 10, true);
      const flags = dirBuf[pos + 25];
      const nlen = dirBuf[pos + 32];
      if (pos + 33 + nlen > limit) break;
      let rawName = "";
      for (let i = 0; i < nlen; i++) rawName += String.fromCharCode(dirBuf[pos + 33 + i]);
      pos += recLen;
      if (rawName === "\x00" || rawName === "\x01") continue;
      if ((flags & 2) !== 0) continue; // skip subdirectories
      const cleanName = rawName.split(";")[0];
      this.rootFiles.set(cleanName.toUpperCase(), {
        name: cleanName,
        lba: elba,
        size: elen,
      });
    }

    if (!this.rootFiles.has("RESOURCE.MAP") || !this.rootFiles.has("RESOURCE.001")) {
      throw new Error("ISO image does not contain RESOURCE.MAP and RESOURCE.001.");
    }
  }

  public hasFile(name: string): boolean {
    return this.rootFiles.has(name.toUpperCase());
  }

  public availableLanguages(): string[] {
    return KNOWN_LANGUAGES.filter((l) => this.rootFiles.has(l));
  }

  public async readFile(name: string): Promise<Uint8Array> {
    const entry = this.rootFiles.get(name.toUpperCase());
    if (!entry) {
      throw new Error(`File not found in CD image: ${name}`);
    }
    const sectors = Math.ceil(entry.size / ISO_SECTOR_DATA);
    const data = await this.readSectors(entry.lba, sectors);
    return data.subarray(0, entry.size);
  }
}

export async function createServerCdSource(info: ServerSourceInfo): Promise<GameSource> {
  if (!info.cdBin || info.cdSize <= 0) {
    throw new Error("No server CD image configured.");
  }
  const reader = new HttpRangeReader(info.cdBin, info.cdSize);
  const iso = await Iso9660Reader.open(reader);

  let cueSpans = new Map<number, { start: number; end: number }>();
  if (info.cdCue) {
    try {
      const resp = await fetch(info.cdCue);
      if (resp.ok) {
        cueSpans = parseCueText(await resp.text(), info.cdSize);
      }
    } catch {
      // CUE optional; ISO files still work without CD audio
    }
  }

  const binName = decodeURIComponent(info.cdBin.split("/").pop() || "CD Image");
  return {
    kind: "server-cd",
    label: cueSpans.size > 0 ? `CD Image (${binName})` : `CD Image (${binName}, no .cue)`,
    hasCdAudio: cueSpans.size > 0,
    availableLanguages: () => iso.availableLanguages(),
    readFile: (name) => iso.readFile(name),
    readOptionalFile: async (name) => {
      if (!iso.hasFile(name)) return new Uint8Array(0);
      return iso.readFile(name);
    },
    readCdTrackPcm:
      cueSpans.size > 0
        ? async (track) => {
            const span = cueSpans.get(track);
            if (!span) return null;
            return reader.read(span.start, span.end + 1);
          }
        : undefined,
  };
}

export function createServerFolderSource(availableLangs?: string[]): GameSource {
  const langs =
    availableLangs && availableLangs.length > 0
      ? KNOWN_LANGUAGES.filter((l) => availableLangs.includes(l))
      : [...KNOWN_LANGUAGES];
  return {
    kind: "server-folder",
    label: "Game Folder (/game/) — No CD Audio",
    hasCdAudio: false,
    availableLanguages: () => langs,
    readFile: async (name) => {
      const resp = await fetch(`/game/${encodeURIComponent(name)}`);
      if (!resp.ok) {
        throw new Error(`Failed to load /game/${name}: HTTP ${resp.status}`);
      }
      return new Uint8Array(await resp.arrayBuffer());
    },
    readOptionalFile: async (name) => {
      try {
        const resp = await fetch(`/game/${encodeURIComponent(name)}`);
        if (!resp.ok) return new Uint8Array(0);
        return new Uint8Array(await resp.arrayBuffer());
      } catch {
        return new Uint8Array(0);
      }
    },
  };
}

export async function createLocalCdSource(files: FileList | File[]): Promise<GameSource> {
  const arr = Array.from(files);
  const cueFile = arr.find((f) => f.name.toLowerCase().endsWith(".cue"));
  let binFile = arr.find((f) => /\.(bin|iso)$/i.test(f.name));
  if (cueFile && arr.length > 1) {
    try {
      const cueText = await cueFile.text();
      const m = /^\s*FILE\s+"?([^"\r\n]+?)"?\s+BINARY/im.exec(cueText);
      if (m) {
        const target = m[1].split(/[\\/]/).pop()?.toUpperCase();
        const exact = arr.find((f) => f.name.toUpperCase() === target);
        if (exact) binFile = exact;
      }
    } catch {
      // keep fallback binFile
    }
  }
  if (!binFile) {
    throw new Error("Please select a .bin or .iso CD image (optionally together with its .cue file).");
  }

  const reader = new FileRangeReader(binFile);
  const iso = await Iso9660Reader.open(reader);

  let cueSpans = new Map<number, { start: number; end: number }>();
  if (cueFile) {
    cueSpans = parseCueText(await cueFile.text(), binFile.size);
  }

  return {
    kind: "local-cd",
    label: cueSpans.size > 0 ? `Local CD (${binFile.name})` : `Local CD (${binFile.name}, no .cue)`,
    hasCdAudio: cueSpans.size > 0,
    availableLanguages: () => iso.availableLanguages(),
    readFile: (name) => iso.readFile(name),
    readOptionalFile: async (name) => {
      if (!iso.hasFile(name)) return new Uint8Array(0);
      return iso.readFile(name);
    },
    readCdTrackPcm:
      cueSpans.size > 0
        ? async (track) => {
            const span = cueSpans.get(track);
            if (!span) return null;
            return reader.read(span.start, span.end + 1);
          }
        : undefined,
  };
}

export function createLocalFolderSource(files: FileList | File[]): GameSource {
  const byUpper = new Map<string, File>();
  for (const f of Array.from(files)) {
    const key = f.name.toUpperCase();
    // Prefer top-level files when duplicates exist inside subfolders.
    const rel = (f as any).webkitRelativePath as string | undefined;
    const depth = rel ? rel.split("/").length : 1;
    const existing = byUpper.get(key);
    const existingDepth = existing
      ? ((existing as any).webkitRelativePath as string | undefined)?.split("/").length ?? 1
      : 999;
    if (!existing || depth < existingDepth) {
      byUpper.set(key, f);
    }
  }
  const langs = KNOWN_LANGUAGES.filter((l) => byUpper.has(l));
  if (!byUpper.has("RESOURCE.MAP") || !byUpper.has("RESOURCE.001") || langs.length === 0) {
    throw new Error(
      "Folder must contain RESOURCE.MAP, RESOURCE.001, and at least one language file (e.g. ENGLISH.DAT)."
    );
  }

  return {
    kind: "local-folder",
    label: "Local Folder — No CD Audio",
    hasCdAudio: false,
    availableLanguages: () => langs,
    readFile: async (name) => {
      const f = byUpper.get(name.toUpperCase());
      if (!f) throw new Error(`File not found in selected folder: ${name}`);
      return new Uint8Array(await f.arrayBuffer());
    },
    readOptionalFile: async (name) => {
      const f = byUpper.get(name.toUpperCase());
      if (!f) return new Uint8Array(0);
      return new Uint8Array(await f.arrayBuffer());
    },
  };
}

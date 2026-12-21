import init, { Viewer, unpack } from "../viewer-pkg/tim2_viewer.js";

// The index and every payload stay in memory. No game files are bundled by Vite.
export const groups = {
  parts: "Parts",
  levels: "Levels",
  mechanics: "Mechanics",
  sprites: "Sprites",
  animations: "Animations",
  screens: "Screens",
  interfaces: "Interfaces",
  fonts: "Fonts",
  palettes: "Palettes",
  sounds: "Sound effects",
  music: "CD music",
  scores: "Scores",
  voices: "Voice lines",
  text: "Text & strings",
  replays: "Replays",
  files: "Files",
};
export type Group = keyof typeof groups;
export type Asset = {
  key: string;
  group: Group;
  title: string;
  file: string;
  source: string;
  size: number;
  offset: number;
  meta: Record<string, any>;
  bytes: () => Promise<Uint8Array>;
};
export const u16 = (b: Uint8Array, i: number) => b[i] | (b[i + 1] << 8);
export const u32 = (b: Uint8Array, i: number) => (u16(b, i) | (u16(b, i + 2) << 16)) >>> 0;
export const hex = (n: number, d = 4) => n.toString(16).padStart(d, "0").toUpperCase();
// The DOS resources use code page 850. The core retains each byte as a character.
const high =
  "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯\u00ad±‗¾¶\u00a7÷¸°¨·¹³²■\u00a0";
const fromDOS = (s: string) => s.replace(/[\x80-\xff]/g, (c) => high[c.charCodeAt(0) - 128]);
export function text(b: Uint8Array) {
  let s = "";
  for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192));
  return fromDOS(s);
}
const kind: Record<string, Group> = {
  PAR: "parts",
  LEV: "levels",
  BMP: "sprites",
  ANM: "animations",
  SCR: "screens",
  PAL: "palettes",
  FNT: "fonts",
  RAW: "sounds",
  ITF: "interfaces",
  REC: "replays",
  VIN: "text",
  RES: "text",
  INF: "text",
};
export const ext = (file: string) => file.split(".").pop()!.toUpperCase();
const bin = "/game/cd/tim2.bin";
const fetched = new Map<string, Promise<Uint8Array>>();
function read(file: string) {
  if (!fetched.has(file))
    fetched.set(
      file,
      fetch("/game/" + file).then(async (r) => {
        if (!r.ok || r.headers.get("Content-Type")?.includes("text/html"))
          throw Error(file + " is missing from game/");
        return new Uint8Array(await r.arrayBuffer());
      }),
    );
  return fetched.get(file)!;
}
export async function range(
  start: number,
  length: number,
  signal?: AbortSignal,
  progress?: (n: number) => void,
) {
  const r = await fetch(bin, {
    signal,
    cache: "no-store",
    headers: { Range: "bytes=" + start + "-" + (start + length - 1) },
  });
  if (r.status !== 206) {
    await r.body?.cancel();
    throw Error("CD access needs an HTTP server with range support.");
  }
  const data = new Uint8Array(length);
  const reader = r.body!.getReader();
  let pos = 0;
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    data.set(value, pos);
    pos += value.length;
    progress?.(pos / length);
  }
  if (pos !== length) throw Error("Incomplete CD read");
  return data;
}
// Mode 1 data tracks have 2048 payload bytes inside each 2352-byte sector.
async function iso(sector: number, offset: number, size: number) {
  const first = sector + Math.floor(offset / 2048),
    skip = offset % 2048;
  const data = await range(first * 2352, Math.ceil((skip + size) / 2048) * 2352);
  const bytes = new Uint8Array(size);
  for (let i = 0, pos = 0; i < data.length; i += 2352) {
    const from = i === 0 ? skip : 0,
      n = Math.min(2048 - from, size - pos);
    bytes.set(data.subarray(i + 16 + from, i + 16 + from + n), pos);
    pos += n;
  }
  return bytes;
}

function index(map: Uint8Array, volume: Uint8Array, source: string) {
  const entries = new Map<string, Asset>();
  for (let i = 0; i < u16(map, 19); i++) {
    const record = u32(map, 25 + 8 * i),
      offset = record + 17,
      size = u32(volume, record + 13);
    const file = text(volume.subarray(record, record + 13))
      .split("\0")[0]
      .toUpperCase();
    if (offset + size > volume.length) throw Error("Truncated " + file + " in " + source);
    entries.set(file, {
      file,
      key: file,
      group: kind[ext(file)] || "files",
      title: file,
      source,
      offset,
      size,
      meta: {},
      bytes: async () => volume.subarray(offset, offset + size),
    });
  }
  return entries;
}

export const pad = (n: number) => String(n).padStart(3, "0");
const pretty = (s: string) =>
  s
    .replace(/\.[^.]*$/, "")
    .replace(/_/g, " ")
    .toLowerCase()
    .replace(/\b[a-z]/g, (c) => c.toUpperCase());
const labels = (b: Uint8Array) =>
  Object.fromEntries(Array.from(text(b).matchAll(/^\s*(\d+)\s+([^\r\n]+)/gm), (m) => [m[1], m[2].trim()]));
const roles = ["Collide", "Update", "Reset", "Flip", "Resize", "Pull", "Draw", "Create"];
function mechanics(exe: Uint8Array, id: number) {
  // DOS MZ header, FBOV directory, DGROUP, then the part-type pointer table.
  const base = u16(exe, 8) * 16;
  const table = u32(exe, (u16(exe, 4) - 1) * 512 + (u16(exe, 2) || 512) + 8);
  const ds = base + u16(exe, table + 83 * 8) * 16,
    p = ds + u16(exe, ds + 0x4ba + 2 * id);
  if (p + 72 > exe.length) throw Error("Invalid part table");
  const handlers = roles.map((name, i) => [
    name,
    hex(u16(exe, p + i * 4 + 2)) + ":" + hex(u16(exe, p + i * 4)),
  ]);
  return {
    p,
    handlers,
    layers: [exe[p + 32], exe[p + 33]].filter((n) => n < 9),
    flags: [36, 38, 40].map((n) => hex(u16(exe, p + n))),
  };
}

function scores(data: Uint8Array, titles: Record<number, string>, source: string, offset: number) {
  const items: Asset[] = [];
  for (let i = 0; i < u16(data, 18); i++) {
    const id = u16(data, 21 + i * 6),
      pos = u32(data, 23 + i * 6),
      size = 8 + u32(data, pos + 4);
    const file = "Score " + id;
    const score = unpack(data.subarray(pos + 12, pos + size));
    const devices: Record<number, number[][]> = {};
    for (let j = 2; j < score.length && score[j] !== 255;) {
      const tracks: number[][] = [];
      devices[score[j++]] = tracks;
      while (j + 5 < score.length && score[j] !== 255) {
        tracks.push([2 + u16(score, j + 2), u16(score, j + 4)]);
        j += 6;
      }
      j++;
    }
    // Some devices have only a control channel (15) and no instruments.
    for (const [code, tracks] of Object.entries(devices)) {
      if (tracks.every(([p]) => (score[p] & 15) === 15)) delete devices[+code];
    }
    const key = "SX-" + source + "-" + id;
    items.push({
      key,
      title: titles[id] || file,
      group: "scores",
      file: file + ".DAT",
      source,
      offset: offset + pos,
      size,
      meta: { id, score, devices },
      bytes: async () => data.subarray(pos, pos + size),
    });
  }
  return items;
}

async function disc(
  exe: Uint8Array | undefined,
  titles: Record<number, string>,
  levels: Asset[],
  prof: string[],
  help: string[],
) {
  const [cue, head, primary] = await Promise.all([
    read("cd/tim2.cue"),
    fetch(bin, { method: "HEAD" }),
    iso(16, 0, 2048),
  ]);
  const result: Asset[] = [];
  const starts = Array.from(
    text(cue).matchAll(/INDEX 01 (\d+):(\d+):(\d+)/g),
    (m) => ((+m[1] * 60 + +m[2]) * 75 + +m[3]) * 2352,
  );
  starts.push(Number(head.headers.get("Content-Length")));
  for (let i = 1; i < starts.length - 1; i++) {
    const track = i + 1,
      size = starts[i + 1] - starts[i],
      offset = starts[i];
    const id = exe && track <= 20 ? u16(exe, u16(exe, 8) * 16 + 0x45d50 + 0x1b2 + 4 * (i - 1)) : 0;
    const file = "Track " + String(track).padStart(2, "0");
    result.push({
      key: "CD-" + track,
      group: "music",
      file,
      title: titles[id] || file,
      source: "cd/tim2.bin",
      offset,
      size,
      meta: { id, track, seconds: size / 176400 },
      bytes: () => range(offset, size),
    });
  }
  const directories = new Set<number>();
  async function folder(start: number, length: number, prefix = "") {
    if (directories.has(start)) return;
    directories.add(start);
    const dir = await iso(start, 0, length);
    const banks: Promise<void>[] = [];
    for (let i = 0; i < dir.length;) {
      if (!dir[i]) {
        i += 2048 - (i % 2048);
        continue;
      }
      const source = text(dir.subarray(i + 33, i + 33 + dir[i + 32])).split(";")[0];
      const sector = u32(dir, i + 2),
        size = u32(dir, i + 10),
        isDirectory = dir[i + 25] & 2;
      i += dir[i];
      if (!source || source.charCodeAt(0) < 32) continue;
      const file = prefix + source;
      if (isDirectory) {
        banks.push(folder(sector, size, file + "/"));
        continue;
      }
      result.push({
        key: "ISO-" + file,
        file,
        title: file,
        group: /\.(CFG|HLP|TXT|BAT|ME)$/i.test(file) ? "text" : "files",
        source: "cd/tim2.bin",
        offset: sector * 2352 + 16,
        size,
        meta: { sector },
        bytes: () => iso(sector, 0, size),
      });
      if (!source.endsWith(".VOC")) continue;
      banks.push(
        (async () => {
          const table = await iso(sector, 0, 2048);
          for (let j = 0; j < u16(table, 0); j++) {
            const offset = u32(table, 2 + 4 * j),
              end = j + 1 < u16(table, 0) ? u32(table, 6 + 4 * j) : size;
            if (!offset || end - offset <= 8) continue;
            const type = source.split(".")[0];
            const target = type === "HELP" || type === "PROFESOR" ? undefined : levels[j];
            const description =
              type === "HELP"
                ? help[j]
                : type === "PROFESOR"
                  ? prof[j]
                  : type === "GOALS"
                    ? target?.meta.description
                    : target?.meta.hints[+type.slice(4) - 1];
            const label = target?.title || description || pretty(source) + " " + (j + 1);
            result.push({
              key: source + "-" + j,
              group: "voices",
              file: type + "-" + pad(j) + ".VOC",
              title: label.slice(0, 95),
              source,
              offset,
              size: end - offset,
              meta: {
                type,
                id: j,
                description,
                links: target ? [target.key] : [type + ".RES"],
                seconds: (end - offset) / 11025,
              },
              bytes: () => iso(sector, offset, end - offset),
            });
          }
        })(),
      );
    }
    await Promise.all(banks);
  }
  await folder(u32(primary, 158), u32(primary, 166));
  return result.sort((a, b) => a.key.localeCompare(b.key, "en", { numeric: true }));
}

export async function library(language: string) {
  const lang = language + ".DAT";
  const [map, volume, dat, exe, sx, loose] = await Promise.all([
    read("RESOURCE.MAP"),
    read("RESOURCE.001"),
    language === "BASE" ? new Uint8Array() : read(lang),
    read("TIM2.EXE").catch(() => undefined),
    read("TIM2.SX").catch(() => undefined),
    fetch("/viewer-files.json")
      .then((r) => r.json())
      .catch(() => []),
    init(),
  ]);
  const core = new Viewer(map, volume, lang, dat);
  const meta = JSON.parse(fromDOS(core.catalog()));
  const files = index(map, volume, "RESOURCE.001");
  if (dat.length) for (const [name, entry] of index(dat, dat, lang)) files.set(name, entry);
  const all = [...files.values()];
  const content = (s: string) => files.get(s)?.bytes() ?? Promise.resolve(new Uint8Array());
  const sounds = labels(await content("SOUND.RES")),
    titles = { ...labels(await content("MUSIC2.RES")), ...labels(await content("MUSIC.RES")) };
  for (const a of files.values()) {
    a.meta = meta[a.file] || {};
    const m = a.meta;
    a.title = m.name || pretty(a.file);
    if (a.group === "parts") {
      const anim = meta["PART" + m.id + ".ANM"];
      m.iconOnly = !anim?.frames;
      m.origins = anim?.origins;
      m.sounds = anim?.sounds;
      m.frames = anim?.frames || 1;
      m.links = ["PART" + m.id + ".ANM", ...(anim?.links || [])];
      if (exe) {
        const info = mechanics(exe, m.id);
        Object.assign(m, info);
        all.push({
          ...a,
          group: "mechanics",
          key: "MECH-" + m.id,
          file: "Part " + m.id,
          source: "TIM2.EXE",
          size: 72,
          offset: info.p,
          bytes: async () => exe.subarray(info.p, info.p + 72),
        });
      }
    }
    if (a.group === "sounds") {
      m.id = Number(a.file.match(/\d+/)?.[0]);
      m.seconds = a.size / 11025;
      a.title = sounds[m.id] || "Effect " + m.id;
    }
    if (/^(sprites|animations)$/.test(a.group)) {
      const match = a.file.match(/^PART(\d+)(\w*)\./);
      if (match) {
        const id = +match[1],
          part = meta["PART" + id + ".PAR"];
        if (part) {
          a.title = part.name + (match[2] ? " " + match[2] : "");
          m.part = id;
        }
      }
    }
    if (a.group === "text" && ext(a.file) !== "INF") m.search = text(await a.bytes());
    if (a.group === "replays") m.frames = JSON.parse(core.replay(a.file)).length;
  }
  const parts = all.filter((a) => a.group === "parts").sort((a, b) => a.meta.id - b.meta.id);
  const soundFiles = new Map(all.filter((a) => a.group === "sounds").map((a) => [a.meta.id, a]));
  for (const a of all) {
    if (!a.meta.sounds) continue;
    a.meta.effects = a.meta.sounds.map((id: number) => soundFiles.get(id)?.key).filter(Boolean);
    if (a.group === "animations")
      for (const id of a.meta.sounds) {
        const effect = soundFiles.get(id);
        if (effect) (effect.meta.links ??= []).push(a.key);
      }
  }
  const levels = all.filter((a) => a.group === "levels").sort((a, b) => a.meta.id - b.meta.id);
  for (const part of parts)
    part.meta.levels = levels
      .filter(
        (l) => l.meta.bin.includes(part.meta.id) || l.meta.parts.some((p: number[]) => p[0] === part.meta.id),
      )
      .map((l) => l.key);
  const packed = files.get("TIM2.SX");
  if (sx) all.push(...scores(sx, titles, "TIM2.SX", 0));
  if (packed) all.push(...scores(await packed.bytes(), titles, "RESOURCE.001", packed.offset));
  for (const [file, size] of loose) {
    const group = /\.(CFG|TXT|BAT|RES|HLP)$/i.test(file) ? "text" : "files";
    all.push({
      group,
      key: "DOS-" + file,
      file,
      title: file,
      source: "game/",
      offset: 0,
      size,
      meta: {},
      bytes: () => read(file),
    });
  }
  const lines = async (name: string) => text(await content(name)).split(/\r?\n/);
  const cd = disc(
    exe,
    titles,
    levels,
    await lines("PROFESOR.RES"),
    (await lines("HELP.RES")).map((line) => line.slice(7)),
  );
  return { all, core, cd };
}

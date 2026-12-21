// Run the actual browser decoders against the local game without exposing a port.
import assert from "node:assert/strict";
import fs from "node:fs";
import { createServer } from "vite";

const vite = await createServer({
  configFile: false,
  server: { middlewareMode: true, ws: false, watch: null },
  optimizeDeps: { noDiscovery: true },
});
const originalFetch = globalThis.fetch;
try {
  const { initSync } = await vite.ssrLoadModule("/web/viewer-pkg/tim2_viewer.js");
  initSync({ module: fs.readFileSync("web/viewer-pkg/tim2_viewer_bg.wasm") });
  const { library, u16 } = await vite.ssrLoadModule("/web/viewer/library.ts");
  const { notes, clip, wav } = await vite.ssrLoadModule("/web/viewer/audio.ts");

  // File-backed responses mimic the Vite byte-range endpoint. Fail on any
  // accidental request for the entire 600+ MiB image.
  globalThis.fetch = async (url, options = {}) => {
    if (url === "/viewer-files.json") return Response.json([]);
    assert.ok(url.startsWith("/game/"));
    const file = "." + url;
    if (options.method === "HEAD")
      return new Response(null, { headers: { "Content-Length": fs.statSync(file).size } });
    if (!file.endsWith(".bin")) return new Response(fs.readFileSync(file));
    const [start, end] = options.headers.Range.slice(6).split("-").map(Number);
    assert.ok(end >= start && end - start < 64 * 1024 * 1024);
    const b = Buffer.alloc(end - start + 1),
      f = fs.openSync(file, "r");
    try {
      assert.equal(fs.readSync(f, b, 0, b.length, start), b.length);
    } finally {
      fs.closeSync(f);
    }
    return new Response(b, { status: 206 });
  };
  let frames = 0;
  function checkFrame(data) {
    const width = u16(data, 0),
      height = u16(data, 2);
    assert.ok(width && height);
    assert.equal(data.length, 4 + width * height);
    frames++;
  }
  for (const [language, cannon] of Object.entries({
    ENGLISH: "Cannon",
    SPANISH: "Cañón",
    FRENCH: "Canon",
    GERMAN: "Kanone",
    BASE: "Cannon",
  })) {
    const { core, all, cd } = await library(language);
    const assets = [...all, ...(await cd)];
    const byKey = new Map(assets.map((a) => [a.key, a]));
    const group = (name) => assets.filter((a) => a.group === name);
    assert.equal(byKey.size, assets.length);
    assert.equal(group("levels").length, 206);
    assert.equal(group("parts").length, 149);
    assert.equal(group("mechanics").length, 149);
    assert.equal(byKey.get("MECH-18").title, cannon);
    assert.equal(byKey.get("PART18.PAR").meta.handlers[1][1], "2354:2266");
    assert.equal(byKey.get("TLEV1.LEV").meta.parts.length, 12);
    for (const a of all) {
      assert.equal((await a.bytes()).length, a.size, a.file);
      switch (a.group) {
        case "levels":
          checkFrame(core.scene(a.file, 1, false));
          break;
        case "palettes":
          assert.equal(core.palette(a.file).length, 1024);
          break;
        case "replays":
          assert.ok(a.meta.frames > 0);
          break;
        case "parts":
        case "interfaces":
        case "screens":
        case "fonts":
          checkFrame(core.frame(a.file, 0));
          break;
        case "animations":
        case "sprites":
          if (!a.meta.frames) {
            assert.equal(a.file, "PART8.ANM");
            assert.equal(a.meta.part, 8);
          }
          for (let i = 0; i < a.meta.frames; i++) checkFrame(core.frame(a.file, i));
          break;
      }
    }
    core.scene("TLEV1.LEV", 0, false);
    const initial = core.states();
    core.thumbnail("TLEV2.LEV");
    assert.equal(core.states(), initial);
    core.scene("", 5, false);
    assert.notEqual(core.states(), initial);
    core.free();
    if (language !== "ENGLISH") continue;
    assert.equal(group("voices").length, 654);
    assert.equal(group("sounds").length, 113);
    assert.equal(group("music").length, 21);
    assert.equal(group("scores").length, 76);
    for (const a of group("scores")) {
      assert.ok(a.meta.devices[7]);
      for (const device of Object.keys(a.meta.devices)) assert.ok(notes(a, device).length > 0, a.key);
    }
    for (const a of [
      ...group("voices"),
      ...group("sounds"),
      byKey.get("CD-2"),
      byKey.get("SX-TIM2.SX-1001"),
    ]) {
      const audio = await clip(a, 7);
      assert.ok(audio.pcm.length > 0, a.key);
      assert.equal(wav(audio).size, audio.pcm.length + 44);
    }
  }
  console.log("Viewer passed for four languages and the base archive.", frames, "raster and scene checks.");
} finally {
  globalThis.fetch = originalFetch;
  await vite.close();
}

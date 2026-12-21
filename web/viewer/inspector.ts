import { Asset, groups, pad, hex, text, ext, u32 } from "./library";
import { Renderer, isPart, animName, audioAsset, raster, canvas, plot } from "./render";
import { clip, wav, waveform, notes } from "./audio";
import { icon } from "./icons";

export const escape = (s: unknown) =>
  String(s ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
export const duration = (v: number) => Math.floor(v / 60) + ":" + String(Math.floor(v % 60)).padStart(2, "0");
export const bytes = (n: number) =>
  n < 1024 ? n + " B" : n < 1048576 ? (n / 1024).toFixed(1) + " KB" : (n / 1048576).toFixed(2) + " MB";
export const button = (id: string, img: string, title: string, cls = "") =>
  `<button type="button" class="icon ${cls}" id="${id}" title="${title}" aria-label="${title}">${icon(img)}</button>`;
let timer = 0;
export function notify(msg: string) {
  const el = document.getElementById("notice")!;
  clearTimeout(timer);
  el.textContent = msg;
  el.classList.add("visible");
  timer = window.setTimeout(() => el.classList.remove("visible"), 2700);
}
function download(file: string, blob: Blob) {
  const url = URL.createObjectURL(blob),
    a = document.createElement("a");
  a.href = url;
  a.download = file;
  a.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 2000);
}
const section = (s: string) => `<h4>${escape(s)}</h4>`;
const rows = (data: Record<string, unknown>) =>
  `<dl>${Object.entries(data)
    .map(([k, v]) => `<div><dt>${escape(k)}</dt><dd>${escape(v)}</dd></div>`)
    .join("")}</dl>`;
const choices = (opts: string[], current: string) =>
  opts.map((o) => `<option ${o === current ? "selected" : ""}>${escape(o)}</option>`).join("");
const rawPreview = (b: Uint8Array) =>
  Array.from({ length: Math.min(Math.ceil(b.length / 8), 128) }, (_, i) => {
    const data = b.subarray(i * 8, i * 8 + 8);
    return (
      hex(i * 8) +
      "  " +
      Array.from(data, (x) => hex(x, 2))
        .join(" ")
        .padEnd(23) +
      "  " +
      Array.from(data, (x) => (x >= 32 && x < 127 ? String.fromCharCode(x) : ".")).join("")
    );
  }).join("\n");
function chunks(b: Uint8Array) {
  let p = 0;
  const items: Record<string, string> = {};
  while (p + 8 <= b.length) {
    const tag = text(b.subarray(p, p + 4)),
      length = u32(b, p + 4);
    if (!/^[A-Z0-9 ]{3}:$/.test(tag)) break;
    items[tag + " @ " + hex(p)] = bytes(length & 0x7fffffff);
    p += 8 + (length >>> 31 ? 0 : length);
    if (Object.keys(items).length > 24) break;
  }
  return Object.keys(items).length ? section("Chunks") + rows(items) : "";
}
export class Inspector {
  asset?: Asset;
  refreshLinks = () => {};
  private cleanup = () => {};
  constructor(
    private root: HTMLElement,
    private renderer: Renderer,
    private files: Map<string, Asset>,
    private stars: Set<string>,
    private favorite: (a: Asset) => void,
    private jump: (key: string) => void,
    private dismiss: () => void,
  ) {}
  clear() {
    this.cleanup();
    this.asset = undefined;
    this.root.innerHTML = '<div class="empty">Select an asset to inspect it</div>';
  }
  show(a: Asset) {
    this.cleanup();
    this.asset = a;
    const { meta: m, group: g, key, file } = a,
      el = this.root,
      r = this.renderer,
      core = r.core;
    const audio = audioAsset(a),
      part = isPart(a),
      scene = g === "levels",
      image = raster(a);
    const frames = Math.max(1, m.frames || 1);
    let shape = 0;
    let frame = 0,
      zoom = 1,
      playing = false,
      interval = 0,
      active = true,
      bounds = g === "mechanics",
      tab = 0;
    let palette = r.defaultPalette(a),
      current: HTMLCanvasElement | undefined;
    const tabs = part
      ? ["Overview", g === "mechanics" ? "Geometry" : "Mechanics", "Source"]
      : scene
        ? ["Overview", "Simulation", "Source"]
        : ["Overview", "Source"];
    const physics: Record<string, number> = { gravity: m.gravity, air: m.air };
    const hasFrames = frames > 1 || scene,
      controls = hasFrames || audio;
    const sound = new Audio();
    let peaks: number[] = [],
      audioBlob: Blob | undefined,
      request = 0,
      device = +Object.keys(m.devices || {}).at(0)!;
    if (m.devices?.[7]) device = 7;
    let downloadTrack: AbortController | undefined;
    const release = () => {
      downloadTrack?.abort();
      sound.pause();
      if (sound.src) URL.revokeObjectURL(sound.src);
      sound.removeAttribute("src");
    };
    this.cleanup = () => {
      active = false;
      request++;
      clearInterval(interval);
      release();
    };
    const $ = (id: string) => el.querySelector<HTMLElement>("#" + id)!;
    const click = (id: string, fn: () => void) => {
      if ($(id)) $(id).onclick = fn;
    };
    const linked = (keys: string[]) =>
      [...new Set(keys)]
        .filter(Boolean)
        .map((k) => {
          const match = this.files.get(k) || this.files.get(k.toUpperCase());
          if (!match) return "";
          return `<button class="link" data-jump="${escape(match.key)}">${icon(match.group, 15)}<span>${escape(match.title)}</span><small>${escape(match.file)}</small>${icon("forward", 13)}</button>`;
        })
        .join("");
    const save = `<button id="favorite" class="icon save ${this.stars.has(key) ? "starred" : ""}" aria-pressed="${this.stars.has(key)}" title="Favorite (F)" aria-label="Favorite">${icon("star")}</button>`;
    el.innerHTML = `<div class="inshead" data-key="${escape(key)}">${button("hide", "back", "Close inspector")}<h3>Inspector</h3>
      <div class="spacer"></div>${save}${button("download", "download", "Download original")}${button("expand", "expand", "Expand preview (Enter)")}</div>
      <div class="inspectBody"><div class="viewer">
      <div class="stage ${audio ? "audio" : image ? "" : "document"}" id="stage">
        <div id="art"></div>
        ${image ? `<span class="measure" id="size"></span><div class="zoom">${button("minus", "minus", "Zoom out")}<button id="fit" title="Fit preview">Fit</button>${button("plus", "plus", "Zoom in")}</div>` : ""}
        ${(part && m.outlines.length) || scene || g === "interfaces" ? button("bounds", "bounds", scene ? "Show goal areas" : part ? "Collision outline" : "Show widget bounds", bounds ? "pressed" : "") : ""}
        ${part && m.outlines.length > 1 ? `<select aria-label="Collision outline" id="shape" ${bounds ? "" : "hidden"}>${m.outlines.map((_: unknown, i: number) => `<option value="${i}">Outline ${i + 1}</option>`).join("")}</select>` : ""}
      </div>
      ${
        controls
          ? `<div class="transport">
        ${audio ? "" : button("prev", scene ? "reset" : "prev", scene ? "Reset simulation" : "Previous frame")}
        ${button("play", "play", scene ? "Run simulation" : "Play", "primary")}
        ${audio ? "" : button("next", "next", scene ? "Step simulation" : "Next frame")}
        ${scene ? "" : `<input type="range" id="scrub" aria-label="Seek" min="0" max="${audio ? 1000 : frames - 1}" value="0">`}
        <output id="position"></output>
        ${audio ? button("loop", "loop", "Loop playback") : `<select aria-label="Playback speed" id="speed"><option>0.25×</option><option>0.5×</option><option selected>1×</option><option>2×</option></select>`}
        </div>`
          : ""
      }</div>
      <div class="info"><div class="identity"><div><h2>${escape(a.title)}</h2><p>${escape(g === "mechanics" ? a.source : file)}${part ? " · Part " + pad(m.id) : " · " + bytes(a.size)}</p></div>
        <span class="badge">${escape(g === "parts" ? "Part" : groups[g])}</span></div>
      <div class="tabs">${tabs.map((t, i) => `<button data-tab="${i}">${t}</button>`).join("")}</div>
      <div id="details"></div></div></div>`;
    el.scrollTop = 0;
    el.onclick = (e) => {
      const b = (e.target as Element).closest("button");
      if (!b) return;
      if (b.dataset.jump) this.jump(b.dataset.jump);
      if (b.dataset.tab) showTab(+b.dataset.tab);
      if (b.dataset.frame) {
        stop();
        frame = +b.dataset.frame;
        draw();
        showTab(tab);
      }
    };
    click("hide", this.dismiss);
    click("expand", () => {
      document.body.classList.toggle("expanded");
      el.scrollTop = 0;
    });
    click("favorite", () => this.favorite(a));
    click("download", async () => {
      try {
        download(file, new Blob([(await a.bytes()) as BlobPart]));
      } catch (e) {
        notify(String(e));
      }
    });
    const art = $("art");
    const seek = $("scrub") as HTMLInputElement;
    const speed = $("speed") as HTMLSelectElement;
    const progress = (value: number) => {
      seek.value = String(value);
      seek.style.setProperty("--pct", (100 * value) / +seek.max + "%");
    };
    function update() {
      if (!controls) return;
      if (audio) {
        const sec = sound.duration || m.seconds || 0;
        $("position").textContent = duration(sound.currentTime) + " / " + duration(sec);
        progress(sec ? (1000 * sound.currentTime) / sec : 0);
        if (current && peaks.length) plot(current, peaks, sec ? sound.currentTime / sec : 0);
      } else {
        $("position").textContent = scene ? "Tick " + frame : frame + 1 + " / " + frames;
        if (!scene) progress(frame);
      }
    }
    function display(c: HTMLCanvasElement) {
      current = c;
      art.replaceChildren(c);
      c.style.width = `min(${zoom * 100}%, ${((zoom * c.width) / c.height) * 100}cqh)`;
      c.style.maxHeight = "none";
      if (image)
        $("size").textContent =
          (part && bounds && m.outlines?.length
            ? c.width / 4 + " × " + c.height / 4
            : c.width + " × " + c.height) + " px";
    }
    function draw(steps = 0, reset = false) {
      try {
        const c = scene
          ? r.colorize(core.scene(reset ? file : "", steps, bounds), palette)
          : r.still(a, frame, bounds, palette, shape);
        display(c);
        update();
        if ($("ops")) $("ops").textContent = commands();
        if ($("outline")) $("outline").textContent = outline();
        if ($("frames")) strip();
        if ($("states")) $("states").textContent = states();
        if ($("pointer")) $("pointer").textContent = pointer();
      } catch (err) {
        stop();
        art.textContent = String(err);
      }
    }
    function pointer() {
      const p = r.replay.get(file)?.[frame];
      return p ? "X " + p[0] + "   Y " + p[1] + "   Buttons " + p[2] + "   Key " + p[3] : "";
    }
    // Keep only a small window of decoded frames in the inspector.
    let stripStart = -1;
    function strip() {
      const root = $("frames"),
        start = Math.floor(frame / 6) * 6;
      if (stripStart !== start) {
        stripStart = start;
        root.replaceChildren();
        for (let i = start; i < Math.min(start + 6, frames); i++) {
          const b = document.createElement("button");
          b.dataset.frame = String(i);
          b.title = "Frame " + (i + 1);
          b.append(r.still(a, i, false, palette), String(i + 1));
          root.append(b);
        }
      }
      for (const b of root.children)
        b.classList.toggle("active", Number((b as HTMLElement).dataset.frame) === frame);
    }
    function outline() {
      const points = m.outlines[shape] || [];
      return (
        points.map(([x, y]: number[], i: number) => pad(i) + "   " + x + ", " + y).join("\n") ||
        "No stored vertices"
      );
    }
    if (scene) {
      const point = (e: MouseEvent) => {
        if (!current) return;
        const box = current.getBoundingClientRect();
        const x = ((e.clientX - box.left) * current.width) / box.width,
          y = ((e.clientY - box.top) * current.height) / box.height;
        const hit = JSON.parse(core.states())
          .reverse()
          .find(([, px, py, w, h]: number[]) => x >= px && y >= py && x < px + w && y < py + h);
        return hit && this.files.get("PART" + hit[0] + ".PAR");
      };
      art.onmousemove = (e) => {
        const target = point(e);
        art.style.cursor = target ? "pointer" : "";
        art.title = target ? "Inspect " + target.title : "";
      };
      art.onclick = (e) => {
        const target = point(e);
        if (target) this.jump(target.key);
      };
    }
    function commands() {
      return (
        JSON.parse(core.commands(animName(a), frame))
          .map(
            ([op, ...args]: number[]) =>
              ["End", "Stop", "Bitmap", "Box", "Line", "Play", "Halt"][op] + "  " + args.join("  "),
          )
          .join("\n") || "Empty frame"
      );
    }
    const states = () =>
      JSON.parse(core.states())
        .map(
          ([id, x, y, , , f, vx, vy, state]: number[], i: number) =>
            `${pad(i)}  ${pad(id)}  ${x},${y}  ${vx},${vy}  ${f}  ${state}`,
        )
        .join("\n");
    const flag = (on: boolean) => {
      playing = on;
      if (!active || !controls) return;
      $("play").innerHTML = icon(on ? "pause" : "play");
      $("play").title = on ? "Pause" : scene ? "Run simulation" : "Play";
      $("play").setAttribute("aria-label", $("play").title);
    };
    function stop() {
      clearInterval(interval);
      flag(false);
      if (audio) sound.pause();
    }
    const advance = (by: number) => {
      if (scene) {
        if (by < 0) {
          frame = 0;
          physics.gravity = m.gravity;
          physics.air = m.air;
          draw(0, true);
          if (tab === 1) showTab(1);
        } else {
          frame++;
          draw(1);
        }
      } else {
        frame = (frame + by + frames) % frames;
        draw();
      }
    };
    const run = () => {
      clearInterval(interval);
      interval = window.setInterval(
        () => advance(1),
        1000 / (scene || g === "replays" ? 24 : 10) / parseFloat(speed.value),
      );
      flag(true);
    };
    const loadClip = async (play = false) => {
      const ticket = ++request;
      release();
      audioBlob = undefined;
      current = undefined;
      peaks = [];
      art.textContent = "Reading audio…";
      try {
        downloadTrack = new AbortController();
        const data = await clip(a, device, downloadTrack.signal, (n) => {
          if (active && ticket === request)
            art.textContent = "Reading CD audio · " + Math.floor(n * 100) + "%";
        });
        if (!active || ticket !== request) return;
        audioBlob = wav(data);
        sound.src = URL.createObjectURL(audioBlob);
        sound.volume = 0.7;
        peaks = waveform(data, 110);
        const c = canvas(660, 280);
        current = c;
        plot(c, peaks);
        art.replaceChildren(c);
        update();
        if (play) await sound.play().catch(() => notify("Press play to start audio"));
      } catch (e) {
        if (active && ticket === request) art.textContent = String(e);
      }
    };
    if (audio) {
      sound.onplay = () => flag(true);
      sound.onpause = () => flag(false);
      sound.onloadedmetadata = sound.ontimeupdate = () => {
        if (active) update();
      };
      click("loop", () => {
        sound.loop = !sound.loop;
        $("loop").classList.toggle("pressed", sound.loop);
      });
      update();
      if (g === "music") {
        art.innerHTML = `<button class="listen">${icon("music", 34)}<b>${duration(m.seconds)} · CD audio</b>Load track</button>`;
        art.querySelector("button")!.onclick = () => loadClip();
      } else void loadClip();
    } else if (image) draw(0, true);
    else
      a.bytes()
        .then((b) => {
          if (!active) return;
          if (ext(file) === "INF") {
            art.textContent = [...this.files.values()]
              .filter((l) => l.group === "levels")
              .sort((a, b) => a.meta.id - b.meta.id)
              .map((l) => pad(l.meta.id) + " " + l.title + "\n" + l.meta.description)
              .join("\n\n");
          } else art.textContent = g === "text" ? text(b) : rawPreview(b);
        })
        .catch((err) => {
          art.textContent = String(err);
        });
    click("play", () => {
      if (playing) stop();
      else if (audio) {
        if (!audioBlob) void loadClip(true);
        else sound.play().catch((e) => notify(String(e)));
      } else run();
    });
    if (seek)
      seek.oninput = () => {
        if (audio) {
          if (sound.duration) sound.currentTime = (+seek.value / 1000) * sound.duration;
          update();
        } else {
          stop();
          frame = +seek.value;
          draw();
        }
      };
    if (speed)
      speed.onchange = () => {
        if (playing) run();
      };
    click("prev", () => {
      stop();
      advance(-1);
    });
    click("next", () => {
      stop();
      advance(1);
    });
    click("bounds", () => {
      bounds = !bounds;
      $("bounds").classList.toggle("pressed", bounds);
      if ($("shape")) $("shape").hidden = !bounds;
      draw();
    });
    if ($("shape"))
      $("shape").onchange = (e) => {
        shape = +(e.target as HTMLSelectElement).value;
        draw();
      };
    function setZoom(z: number) {
      zoom = Math.min(6, Math.max(0.5, z));
      $("fit").textContent = zoom === 1 ? "Fit" : zoom + "×";
      art.classList.toggle("pan", zoom > 1);
      draw();
      art.scrollTop = (art.scrollHeight - art.clientHeight) / 2;
      art.scrollLeft = (art.scrollWidth - art.clientWidth) / 2;
    }
    click("plus", () => setZoom(zoom + 0.5));
    click("minus", () => setZoom(zoom - 0.5));
    click("fit", () => setZoom(1));
    const links = (keys: string[], title: string) => {
      const html = linked(keys);
      return html ? section(title) + html : "";
    };
    const details = $("details");
    const original = () =>
      `<button class="secondary" id="original">${icon("download", 15)}Original bytes</button>`;
    const showTab = (index: number) => {
      tab = index;
      el.querySelectorAll(".tabs button").forEach((b, i) => b.classList.toggle("active", i === index));
      const source = index === tabs.length - 1;
      let html = "";
      if (source) {
        html = rows({
          Container: a.source,
          Record: file,
          Offset: "0x" + hex(a.offset, 6),
          Length: a.size.toLocaleString("en") + " bytes",
        });
        html += `<div class="exports">${original()}${audio || image ? `<button class="secondary" id="export">${icon("download", 15)}${audio ? "WAV" : "PNG"}</button>` : ""}</div>`;
        html += '<div id="raw"></div>';
        if (g !== "music")
          a.bytes()
            .then((b) => {
              if (active && $("raw"))
                $("raw").innerHTML =
                  chunks(b) +
                  section("Hex · first " + Math.min(1024, b.length) + " bytes") +
                  `<pre>${escape(rawPreview(b))}</pre>`;
            })
            .catch((e) => notify(String(e)));
      } else if (g === "mechanics" && index === 1) {
        html = rows({
          "Minimum size": m.min.join(" × "),
          "Maximum size": m.max.join(" × "),
          Extent: m.extent.join(" × "),
        });
        html +=
          section("Outline · vertex and position") + '<pre id="outline">' + escape(outline()) + "</pre>";
        html += section("Frame instructions") + '<pre id="ops">' + escape(commands()) + "</pre>";
      } else if (part && (index === 1 || g === "mechanics")) {
        html =
          section("Physical properties") +
          rows({
            Mass: m.mass,
            Density: m.density,
            Bounce: m.bounce,
            Friction: m.friction,
            "Terminal velocity": m.terminal,
            "Outline frames": m.outlines.length,
            "Vertex count": m.vertices,
            Options: "0x" + hex(m.options),
          });
        if (m.handlers)
          html +=
            section("TIM2.EXE · behavior pointers") +
            rows(Object.fromEntries(m.handlers)) +
            rows({ Layers: m.layers.join(", "), Flags: m.flags.join(" ") });
        if (index === 1)
          html +=
            links(["MECH-" + m.id], "Collision outline") +
            section("Frame instructions") +
            '<pre id="ops">' +
            escape(commands()) +
            "</pre>";
        if (g === "mechanics") html += links(["PART" + m.id + ".PAR"], "Part record");
      } else if (scene && index === 1) {
        html = `<p>Preview the machine with the Rust simulation. Changes last until reset.</p>
          ${[
            ["Gravity", "gravity", 512],
            ["Air density", "air", 128],
          ]
            .map(
              ([label, id, v]) =>
                `<label class="physics">${label}<input type="range" id="${id}" min="0" max="${v}" value="${physics[id]}"><output>${physics[id]}</output></label>`,
            )
            .join("")}
          ${section("Live part states")}<small>Slot · type · position · velocity · frame · state</small><pre id="states">${states()}</pre>`;
      } else {
        if (m.description && m.description !== a.title)
          html += `<p class="description">${escape(m.description)}</p>`;
        if ((part || g === "animations" || g === "sprites") && frames > 1) html += '<div id="frames"></div>';
        if (m.effects?.length) html += links(m.effects, "Sound cues");
        if (m.iconOnly || (g === "animations" && !m.frames))
          html += "<p>No stored animation frames. Showing the parts-bin icon.</p>";
        if (part) {
          html +=
            section("Properties") +
            rows({ Mass: m.mass, Density: m.density, Bounce: m.bounce, Friction: m.friction });
          if (m.choices.length)
            html +=
              section("Settings") +
              m.choices
                .map(
                  ([tag, title]: [number, string]) =>
                    `<button class="link" data-frame="${this.files.get(animName(a))?.meta.tags.find((t: number[]) => t[0] === tag)?.[1] || 0}">${escape(title)}</button>`,
                )
                .join("");
          html +=
            links(m.links, "Animation & sprites") + links(m.levels, "Used in " + m.levels.length + " levels");
        }
        if (scene) {
          html += rows({
            "On the field": m.parts.length,
            "In the bin": m.bin.length,
            Gravity: m.gravity,
            "Air density": m.air,
          });
          for (const hint of m.hints.filter(Boolean))
            html += `<details><summary>Hint</summary><p>${escape(hint)}</p></details>`;
          html += links(
            [
              "GOALS.VOC-" + (m.id - 1),
              ...Array.from({ length: 8 }, (_, j) => "HINT" + (j + 1) + ".VOC-" + (m.id - 1)),
            ],
            "Voice lines",
          );
          html += links(
            m.parts.map((p: number[]) => "PART" + p[0] + ".PAR"),
            "On the field",
          );
          html += links(
            m.bin.map((id: number) => "PART" + id + ".PAR"),
            "In the bin",
          );
          html += links(["SX-TIM2.SX-" + m.music], "Music");
        }
        if (g === "animations" || g === "sprites") {
          html += rows({ Frames: m.frames, Storage: bytes(a.size) });
          if (m.part != null) html += links(["PART" + m.part + ".PAR"], "Part");
          if (g === "animations")
            html += section("Frame instructions") + '<pre id="ops">' + escape(commands()) + "</pre>";
          if (m.tags?.length)
            html +=
              section("Jump to tag") +
              `<div class="tags">${m.tags.map(([id, n]: number[]) => `<button data-frame="${n}">${id}</button>`).join("")}</div>`;
          html += links(m.links || [], "Bitmaps");
        }
        if (g === "interfaces")
          html +=
            links(m.links, "Animation") +
            section(m.widgets.length + " widgets") +
            rows(
              Object.fromEntries(
                m.widgets.map(([id, t, x, y, w, h]: number[]) => [
                  "ID " + id + " · " + t,
                  x + "," + y + " · " + w + "×" + h,
                ]),
              ),
            );
        if (g === "fonts")
          html += rows({
            Glyphs: m.count,
            "First character": m.first,
            "Maximum width": m.width,
            Height: m.height,
            Baseline: m.baseline,
          });
        if (g === "palettes") {
          const pal = r.palette(file);
          html +=
            section("256 VGA colors · click to copy") +
            `<div class="colors">${Array.from({ length: 256 }, (_, i) => {
              const code = "#" + Array.from(pal.slice(i * 4, i * 4 + 3), (x) => hex(x, 2)).join("");
              return `<button style="background:${code}" title="${i} · ${code}" data-color="${code}"></button>`;
            }).join("")}</div>`;
        }
        if (g === "replays")
          html +=
            section("Recorded pointer path") +
            `<pre id="pointer">${pointer()}</pre>` +
            rows({ Frames: frames, Duration: duration(frames / 24) });
        if (audio) {
          if (g === "scores") {
            html += `<p>SSM sequence · software synth preview</p><label class="pick">Arrangement<select id="device">${Object.keys(
              m.devices,
            )
              .map(
                (k) =>
                  `<option value="${k}" ${+k === device ? "selected" : ""}>${({ 0: "AdLib", 7: "General MIDI", 12: "MT-32" } as Record<string, string>)[k] || "Device " + k}</option>`,
              )
              .join("")}</select></label>`;
            html += rows({ ID: m.id, Tracks: m.devices[device]?.length, Notes: notes(a, device).length });
          } else
            html += rows(
              g === "music"
                ? { "CD track": m.track, Duration: duration(m.seconds), Format: "44.1 kHz · 16-bit stereo" }
                : { "Record ID": m.id, Format: "11,025 Hz · 8-bit mono", Bank: a.source },
            );
          if (m.links) html += links(m.links, "Related");
          if (g === "music") html += links(["SX-TIM2.SX-" + m.id], "Score");
        }
        if (["text", "files"].includes(g))
          html += rows({ File: file, Size: bytes(a.size), Source: a.source });
        if (image && !["replays", "palettes"].includes(g))
          html += `<label class="pick">Palette<select id="palette">${choices(
            [...this.files.values()].filter((p) => p.group === "palettes").map((p) => p.file),
            palette,
          )}</select></label>`;
      }
      details.innerHTML = html;
      if ($("frames")) {
        stripStart = -1;
        strip();
      }
      click("original", () => $("download").click());
      click("export", async () => {
        if (audio) {
          if (!audioBlob) await loadClip();
          if (audioBlob) download(file + ".wav", audioBlob);
        } else
          current?.toBlob((b) => {
            if (b) download(file + "-" + frame + ".png", b);
          });
      });
      if ($("palette"))
        $("palette").onchange = (e) => {
          palette = (e.target as HTMLSelectElement).value;
          stripStart = -1;
          draw();
        };
      if ($("device"))
        $("device").onchange = (e) => {
          device = +(e.target as HTMLSelectElement).value;
          stop();
          void loadClip();
          showTab(0);
        };
      for (const id of ["gravity", "air"])
        if ($(id))
          $(id).oninput = (e) => {
            const target = e.target as HTMLInputElement;
            target.nextElementSibling!.textContent = target.value;
            physics[id] = +target.value;
            core.physics(physics.gravity, physics.air);
          };
      details.querySelectorAll<HTMLElement>("[data-color]").forEach(
        (b) =>
          (b.onclick = async () => {
            try {
              await navigator.clipboard.writeText(b.dataset.color!);
              notify("Copied " + b.dataset.color);
            } catch {
              notify(b.dataset.color!);
            }
          }),
      );
    };
    this.refreshLinks = () => {
      if (active && tab === 0) showTab(0);
    };
    showTab(0);
  }
}

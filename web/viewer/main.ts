import { library, groups, Asset, pad, ext } from "./library";
import { icon } from "./icons";
import { Renderer, audioAsset, isPart, raster } from "./render";
import { Inspector, button, escape, duration, bytes, notify } from "./inspector";

const $ = (s: string) => document.getElementById(s)!;
const query = $("query") as HTMLInputElement,
  language = $("language") as HTMLSelectElement,
  sort = $("sort") as HTMLSelectElement;
const dialog = $("dialog") as HTMLDialogElement;
const navigation = {
  Library: ["all", "star"],
  Game: ["parts", "levels", "mechanics"],
  Graphics: ["sprites", "animations", "screens", "interfaces", "palettes", "fonts"],
  Audio: ["sounds", "music", "scores", "voices"],
  Resources: ["text", "replays", "files"],
};
const labels: Record<string, string> = { ...groups, all: "All assets", star: "Favorites" };
const favorites = new Set<string>(JSON.parse(localStorage.getItem("tim2.viewer.stars") || "[]"));
const featured = [
  18, 4, 14, 12, 24, 36, 9, 15, 42, 19, 29, 79, 35, 6, 54, 32, 17, 109, 113, 13, 39, 16, 56, 61, 0, 68, 31,
  50,
];
const names = new Intl.Collator("en", { numeric: true, sensitivity: "base" });
let assets: Asset[] = [],
  visible: Asset[] = [],
  current: Asset | undefined,
  category = "parts",
  filter = "",
  list = false;
let render: Renderer,
  inspector: Inspector,
  version = 0,
  painted = 0;
const byKey = new Map<string, Asset>();
const isMobile = () => window.matchMedia("(max-width: 1000px)").matches;
const inspectorOpen = () => !isMobile() || document.body.classList.contains("inspecting");
const star = (key: string) => (favorites.has(key) ? " starred" : "");

document.querySelectorAll<HTMLElement>("[data-icon]").forEach((el) => {
  el.innerHTML = icon(el.dataset.icon!);
  if (el.title) el.setAttribute("aria-label", el.title);
});
function action(id: string, fn: () => void) {
  $(id).onclick = fn;
}
function dismiss() {
  document.body.classList.remove("inspecting", "navigating", "expanded");
}
action("menu", () => document.body.classList.toggle("navigating"));
action("shade", dismiss);
action("keys", () => {
  dialog.innerHTML = `<div class="row"><h2>Keyboard shortcuts</h2>${button("close", "Close", "close")}</div>${[
    ["Search", "/"],
    ["Move selection", "← ↑ ↓ →"],
    ["Play or pause", "Space"],
    ["Previous / next frame", "[  ]"],
    ["Favorite", "F"],
    ["Expand preview", "Enter"],
    ["Close or clear", "Esc"],
    ["Shortcuts", "?"],
  ]
    .map(([l, k]) => `<p class="row">${l}<kbd>${k}</kbd></p>`)
    .join("")}`;
  dialog.querySelector("button")!.onclick = () => dialog.close();
  dialog.showModal();
});
function rail() {
  const counts: Record<string, number> = {
    all: assets.length,
    star: assets.filter((a) => favorites.has(a.key)).length,
  };
  for (const a of assets) counts[a.group] = (counts[a.group] || 0) + 1;
  $("categories").innerHTML = Object.entries(navigation)
    .map(
      ([title, items]) =>
        `<h3>${title}</h3>${items
          .map(
            (
              key,
            ) => `<button data-group="${key}" class="${key === category ? "on" : ""}" aria-current="${key === category ? "page" : "false"}">
    ${icon(key)}<span>${labels[key]}</span><small>${counts[key]?.toLocaleString("en") ?? "–"}</small></button>`,
          )
          .join("")}`,
    )
    .join("");
}
function subtype(a: Asset) {
  if (a.group === "levels")
    return (
      {
        TLEV: "Tutorial",
        ELEV: "Easy",
        MLEV: "Medium",
        HLEV: "Hard",
        RLEV: "Very hard",
        HH: "Head-to-head",
      } as Record<string, string>
    )[a.file.replace(/\d+\.LEV$/, "")];
  if (a.group === "voices") return a.meta.type;
  if (a.group === "scores") return a.source;
  if (a.group === "files" || a.group === "text") return ext(a.file);
  return labels[a.group];
}
function navigate(group: string, key?: string, pop = false) {
  dismiss();
  query.value = "";
  filter = "";
  category = group;
  setList(layouts.get(group) ?? ["music", "voices", "scores", "sounds", "text", "files"].includes(group));
  sort.innerHTML = `<option value="">${["parts", "mechanics"].includes(group) ? "Featured" : "Default"}</option><option value="name">Name A–Z</option><option value="id">Asset ID</option><option value="size">Largest</option><option value="frames">Most frames</option>`;
  rail();
  results(key);
  if (pop && current) select(current, true);
}
function jump(key: string) {
  const found = byKey.get(key) || byKey.get(key.toUpperCase());
  if (found) {
    if (current !== found) history.pushState(null, "", "#" + encodeURIComponent(found.key));
    navigate(found.group, found.key, true);
  } else notify("Asset unavailable in this language");
}
window.onhashchange = () => {
  const found = byKey.get(decodeURIComponent(location.hash.slice(1)));
  if (found) navigate(found.group, found.key, true);
};
$("categories").onclick = (e) => {
  const g = (e.target as Element).closest("button")?.dataset.group;
  if (!inspector) {
    if (g) {
      category = g;
      rail();
      dismiss();
    }
    return;
  }
  if (g) navigate(g);
};
function smallText(a: Asset) {
  if (category === "all" || category === "star" || query.value) return labels[a.group];
  if (isPart(a)) return "#" + pad(a.meta.id);
  if (a.group === "levels") return subtype(a) + " · " + a.file;
  if (a.group === "scores") return "ID " + a.meta.id + " · " + a.source;
  if (audioAsset(a))
    return (
      a.file + " · " + (a.meta.seconds < 1 ? a.meta.seconds.toFixed(2) + " s" : duration(a.meta.seconds))
    );
  return a.title === a.file ? a.source + " · " + bytes(a.size) : a.file;
}
const thumbnail = (a: Asset) => raster(a) || a.group === "sounds" || a.group === "scores";
function card(a: Asset) {
  const frameCount =
    a.meta.frames > 1 && a.group !== "replays"
      ? `<small class="frames">${icon("all", 12)}${a.meta.frames}</small>`
      : "";
  return `<article class="card${current === a ? " picked" : ""}${isPart(a) ? " compact" : ""}" data-key="${escape(a.key)}">
    <button class="select" title="${escape(a.title + " · " + a.file)}">
      <div class="tile">${thumbnail(a) ? "" : a.group === "music" ? `<span class="disc">${String(a.meta.track).padStart(2, "0")}</span>` : icon(a.group, 32)}</div>
      ${frameCount}<div class="caption"><strong>${escape(a.title)}</strong><small>${escape(smallText(a))}</small></div>
    </button><button class="save${star(a.key)}" title="Favorite" aria-label="Favorite ${escape(a.title)}" aria-pressed="${favorites.has(a.key)}">${icon("star", 16)}</button></article>`;
}
// Decode only visible tiles, even for an unfiltered search over the whole disc.
const observer = new IntersectionObserver(
  (entries) => {
    for (const e of entries)
      if (e.isIntersecting) {
        const card = e.target as HTMLElement;
        observer.unobserve(card);
        const a = byKey.get(card.dataset.key!)!;
        if (!a || !thumbnail(a)) continue;
        render
          .thumbnail(a)
          .then((c) => {
            const area = card.querySelector(".tile")!;
            c.className = ["levels", "screens", "interfaces", "palettes"].includes(a.group) ? "wide" : "";
            area.replaceChildren(c);
          })
          .catch(() => {
            card.querySelector(".tile")!.innerHTML = icon(a.group, 34);
          });
      }
  },
  { root: $("scroll"), rootMargin: "200px" },
);
function append(end = painted + 72) {
  const root = $("collection"),
    start = painted;
  painted = Math.min(visible.length, end);
  root.insertAdjacentHTML("beforeend", visible.slice(start, painted).map(card).join(""));
  for (let i = start; i < painted; i++) observer.observe(root.children[i]);
}
$("scroll").onscroll = () => {
  const el = $("scroll");
  if (el.scrollHeight - el.scrollTop < el.clientHeight + 350 && painted < visible.length) append();
};
function results(preferred?: string) {
  const words = query.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const scope = words.length ? "all" : category;
  const pool = assets.filter((a) => {
    if (scope === "star") return favorites.has(a.key);
    if (scope !== "all") return a.group === scope;
    if (!words.length) return true;
    const search = [
      a.title,
      a.file,
      a.source,
      a.meta.id,
      a.meta.description,
      a.meta.hints,
      a.meta.search,
      labels[a.group],
      a.meta.id != null ? "#" + pad(a.meta.id) : "",
    ]
      .join(" ")
      .toLowerCase();
    return words.every((w) => search.includes(w));
  });
  const facets = new Set(
    scope === "levels"
      ? ["Tutorial", "Easy", "Medium", "Hard", "Very hard", "Head-to-head"]
      : pool.map(subtype),
  );
  if (!facets.has(filter)) filter = "";
  const tabs = words.length || ["all", "levels", "voices", "scores", "files", "text", "star"].includes(scope);
  $("filters").innerHTML =
    tabs && facets.size > 1
      ? ["", ...facets]
          .map(
            (label) =>
              `<button data-filter="${escape(label)}" class="${filter === label ? "on" : ""}">${escape(label || "All")}</button>`,
          )
          .join("")
      : "";
  visible = pool.filter((a) => !filter || subtype(a) === filter);
  const rank = (a: Asset) => {
    if (!["parts", "mechanics"].includes(scope)) return 0;
    const i = featured.indexOf(a.meta.id);
    return i < 0 ? 1000 : i;
  };
  visible.sort((a, b) => {
    const alpha = names.compare(a.title, b.title);
    if (sort.value === "name") return alpha;
    if (sort.value === "size") return b.size - a.size || alpha;
    if (sort.value === "frames") return (b.meta.frames || 0) - (a.meta.frames || 0) || alpha;
    const order =
      (a.meta.track ?? a.meta.id ?? 0) - (b.meta.track ?? b.meta.id ?? 0) || names.compare(a.file, b.file);
    if (sort.value === "id") return order;
    if (words.length)
      return +!a.title.toLowerCase().includes(words[0]) - +!b.title.toLowerCase().includes(words[0]) || alpha;
    if (scope === "scores")
      return (
        names.compare(b.source, a.source) || Number(a.meta.id < 1000) - Number(b.meta.id < 1000) || order
      );
    if (scope === "voices") return names.compare(a.meta.type, b.meta.type) || order;
    return rank(a) - rank(b) || order;
  });
  $("heading").textContent = words.length ? "Results" : labels[category];
  $("count").textContent = visible.length.toLocaleString("en");
  observer.disconnect();
  $("collection").replaceChildren();
  $("scroll").scrollTop = 0;
  painted = 0;
  if (!visible.length) {
    const empty = scope === "star";
    $("collection").innerHTML =
      `<div class="empty">${icon(empty ? "star" : "search", 36)}<h2>${empty ? "No favorites yet" : "No assets found"}</h2><p>${empty ? "Use the star on a card to save it here." : "Try another search or collection."}</p><button id="clear">Browse parts</button></div>`;
    action("clear", () => navigate("parts"));
    current = undefined;
    inspector.clear();
    return;
  }
  const i = Math.max(
    0,
    visible.findIndex((a) => a.key === preferred),
  );
  append(Math.max(72, i + 1));
  select(visible[i], false, i > 0);
}
function select(a: Asset, open = true, scroll = false) {
  if (!a) return;
  if (open && isMobile()) document.body.classList.add("inspecting");
  const i = visible.indexOf(a);
  if (i >= painted) append(i + 20);
  $("collection").querySelector(".picked")?.classList.remove("picked");
  const card = $("collection").children[i];
  card?.classList.add("picked");
  if (scroll) card?.scrollIntoView({ block: "nearest" });
  if (current !== a || !inspector.asset || inspector.asset !== a) {
    current = a;
    inspector.show(a);
  }
  const hash = "#" + encodeURIComponent(a.key);
  if (location.hash !== hash) history.replaceState(null, "", hash);
}
function favorite(a: Asset) {
  const { key } = a;
  if (favorites.has(key)) favorites.delete(key);
  else favorites.add(key);
  localStorage.setItem("tim2.viewer.stars", JSON.stringify([...favorites]));
  rail();
  if (category === "star" && !query.value) results(current?.key);
  const buttons = document.querySelectorAll(`[data-key="${CSS.escape(key)}"] .save`);
  buttons.forEach((el) => {
    el.classList.toggle("starred", favorites.has(key));
    el.setAttribute("aria-pressed", String(favorites.has(key)));
  });
}
$("collection").onclick = (e) => {
  const target = e.target as Element;
  const key = target.closest<HTMLElement>(".card")?.dataset.key;
  if (key) {
    const a = byKey.get(key)!;
    if (target.closest(".save")) favorite(a);
    else select(a);
  }
};
$("filters").onclick = (e) => {
  const label = (e.target as HTMLElement).closest("button")?.dataset.filter;
  if (label != null) {
    filter = label;
    results();
  }
};
const layouts = new Map<string, boolean>();
function setList(on: boolean) {
  list = on;
  $("collection").classList.toggle("list", list);
  $("list").classList.toggle("active", list);
  $("grid").classList.toggle("active", !list);
  $("list").setAttribute("aria-pressed", String(list));
  $("grid").setAttribute("aria-pressed", String(!list));
}
for (const id of ["list", "grid"])
  action(id, () => {
    setList(id === "list");
    layouts.set(category, list);
    if (current) select(current, false, true);
  });
query.oninput = () => {
  filter = "";
  if (inspector) results();
};
sort.onchange = () => results();
document.addEventListener("keydown", (e) => {
  if (dialog.open || e.altKey || e.ctrlKey || e.metaKey || !inspector) return;
  if (e.key === "Escape") {
    if (document.body.className) dismiss();
    else if (query.value) {
      query.value = "";
      filter = "";
      results();
    }
    query.blur();
    return;
  }
  if (e.target === query && e.key === "Enter" && current) {
    query.blur();
    select(current);
    return;
  }
  if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
  if (e.key === "/") {
    e.preventDefault();
    query.focus();
    query.select();
    return;
  }
  if (e.key === "?") {
    $("keys").click();
    return;
  }
  if (!current) return;
  if (["ArrowRight", "ArrowLeft", "ArrowUp", "ArrowDown"].includes(e.key)) {
    e.preventDefault();
    const columns = list ? 1 : getComputedStyle($("collection")).gridTemplateColumns.split(" ").length;
    const delta =
      e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? columns : -columns;
    select(visible[visible.indexOf(current) + delta], false, true);
  } else if (e.key === "f") favorite(current);
  else if (e.key === "Enter" && !(e.target instanceof HTMLButtonElement)) {
    select(current);
    document.body.classList.toggle("expanded");
  } else if (inspectorOpen() && [" ", "[", "]"].includes(e.key)) {
    e.preventDefault();
    $(e.key === " " ? "play" : e.key === "[" ? "prev" : "next")?.click();
  }
});
async function load() {
  const ticket = ++version;
  language.disabled = true;
  const preferred = decodeURIComponent(location.hash.slice(1));
  $("status").classList.remove("ready");
  $("status").title = "";
  $("status").textContent = "Reading archives";
  try {
    const { core, all, cd } = await library(language.value);
    inspector?.clear();
    render?.core.free();
    render = new Renderer(core);
    inspector = new Inspector($("detail"), render, byKey, favorites, favorite, jump, dismiss);
    function add(list: Asset[]) {
      for (const a of list) byKey.set(a.key, a);
    }
    assets = all;
    byKey.clear();
    add(all);
    current = undefined;
    const start = byKey.get(preferred);
    const pendingQuery = query.value;
    navigate(start?.group || category, start?.key);
    if (pendingQuery) {
      query.value = pendingQuery;
      results();
    }
    $("status").textContent = "Archives loaded";
    $("status").classList.add("ready");
    const before = current;
    try {
      const tracks = await cd;
      if (ticket !== version) return;
      assets.push(...tracks);
      add(tracks);
      rail();
      if (preferred && tracks.some((a) => a.key === preferred) && current === before) jump(preferred);
      else if (["music", "voices", "all", "star", "files", "text"].includes(category) || query.value)
        results(current?.key);
      else if (current?.group === "levels") inspector.refreshLinks();
    } catch (err) {
      $("status").classList.remove("ready");
      $("status").textContent = "CD unavailable";
      $("status").title = String(err);
    }
  } catch (err) {
    $("status").textContent = "Load failed";
    $("collection").innerHTML =
      `<div class="empty"><h2>Couldn’t open archives</h2><p>${escape(String(err))}</p><p>Check game/ and serve this page with Vite.</p></div>`;
    console.error(err);
  } finally {
    language.disabled = false;
  }
}
language.onchange = load;
$("collection").innerHTML = '<div class="placeholder"></div>'.repeat(16);
rail();
load();

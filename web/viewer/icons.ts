const paths: Record<string, string> = {
  star: "m12 2 3.1 6.4 7 1-5.1 5 .9 7-5.9-3.3-6.1 3.3 1-7-5-5 7-1z",
  parts: "M12 2 3 7v10l9 5 9-5V7z M3 7l9 5 9-5m-9 5v10M7.5 4.5l9 5",
  levels: "M2 5l7-3 6 3 7-3v17l-7 3-6-3-7 3z M9 2v17m6-14v17",
  mechanics: "M14 6a5 5 0 0 0-5.9 6L2 18l4 4 6-6a5 5 0 0 0 6-6l-3 3-4-4z M14 6l4-4 4 4-4 4",
  sprites: "M3 3h18v18H3z M3 17l5-5 4 4 4-6 5 6 M8 8h.1",
  animations: "M2 5h20v15H2z M2 10h20M6 10l4-5m3 5 4-5m-7 8v4l4-2z",
  screens: "M2 4h20v13H2z M12 17v4m-5 0h10",
  interfaces: "M3 3h18v18H3z M3 9h18M10 9v12",
  palettes: "M12 2a10 10 0 1 0 0 20c4-1-3-7 4-7h2c6 0 4-13-6-13M7 10h.2M12 7h.2m4.5 3h.2M7 15h.2",
  fonts: "M4 8V4h16v4m-8-4v16m-4 0h8",
  sounds: "M3 10v4m4-8v12m5-16v20m5-15v10m4-7v4",
  music: "M9 17V5l12-3v13M9 9l12-3M9 17a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0m12-2a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0",
  scores: "M2 4h20v16H2z M7 4v16m5-16v16m5-16v16M6 4v9h2V4m8 0v9h2V4",
  voices: "M9 5a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0zM5 10v1a7 7 0 0 0 14 0v-1M12 18v4m-4 0h8",
  files: "M3 5h7l2 3h9v12H3z",
  text: "M5 2h10l4 4v16H5z M14 2v5h5m-10 4h6m-6 4h6m-6 4h3",
  replays: "M3 11a9 9 0 1 1 2 7M3 5v6h6m1-3v8l6-4z",
  play: "M6 3v18l15-9z",
  pause: "M6 4h4v16H6zM15 4h4v16h-4z",
  prev: "M5 5v14m14 0L8 12l11-7z",
  next: "M19 5v14M5 19l11-7L5 5z",
  back: "m15 6-6 6 6 6",
  forward: "m9 6 6 6-6 6",
  down: "m6 9 6 6 6-6",
  sort: "M3 5h13M3 11h9M3 17h5M18 10v11l-4-4m4 4 4-4",
  grid: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
  list: "M3 5h2v2H3zm0 6h2v2H3zm0 6h2v2H3zM10 6h11m-11 6h11m-11 6h11",
  search: "M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0m-2 6 6 6",
  close: "m5 5 14 14M19 5 5 19",
  menu: "M3 5h18M3 12h18M3 19h18",
  expand: "M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6",
  download: "M4 16v5h16v-5M12 3v13l5-5m-5 5-5-5",
  globe: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 2q-8 10 0 20 8-10 0-20M2 12h20",
  game: "M8 6h8c4 0 5 5 6 12 0 3-3 3-6-1H8c-3 4-6 4-6 1C3 11 4 6 8 6M6 11h5m-2.5-2.5v5M16 12h.2M18 10h.2",
  arrow: "M6 18 18 6M7 6h11v11",
  plus: "M4 12h16M12 4v16",
  minus: "M4 12h16",
  keyboard: "M2 5h20v14H2zM6 9h.1m3.9 0h.1m3.9 0h.1m3.9 0h.1M6 12h.1m3.9 0h.1m3.9 0h.1m3.9 0h.1M8 15h8",
  reset: "M4 10a8 8 0 1 1 1 7M4 4v6h6",
  bounds: "M4 4h4v4H4zM16 4h4v4h-4zM4 16h4v4H4zM16 16h4v4h-4zM8 6h8m2 2v8M6 8v8m2 2h8",
  all: "M2 7 12 2l10 5-10 5z M2 12l10 5 10-5M2 17l10 5 10-5",
  check: "m4 12 5 5L20 6",
  loop: "M3 11V6h17m-4-4 4 4-4 4m5 3v5H4m4 4-4-4 4-4",
  copy: "M9 8h12v13H9zM5 16H3V3h12v2",
};
export function icon(name: string, size = 18) {
  return (
    '<svg aria-hidden="true" width="' +
    size +
    '" height="' +
    size +
    '" viewBox="0 0 24 24" fill="' +
    (["play", "pause", "next", "prev"].includes(name) ? "currentColor" : "none") +
    '" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"><path d="' +
    paths[name] +
    '"/></svg>'
  );
}

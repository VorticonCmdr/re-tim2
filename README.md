# The Incredible Machine 2 (Web Port)

A browser port of *The Incredible Machine 2* (1994) compiled to WebAssembly. It loads your own unmodified original game files directly in the browser without any pre-extraction step.

No copyrighted game files are included in this repository.

## Required game files

You can provide the original DOS game files either as a CD image or as an installed game folder:

- **CD image (`.bin`/`.cue` or `.iso`):**
  - Place the files in `game/cd/` (or `game/`) to have the server detect them automatically, or select them from the file picker in the browser.
  - Using a `.bin`/`.cue` image also enables the original CD audio music tracks.
- **Game folder:**
  - Place the original files (`RESOURCE.MAP`, `RESOURCE.001`, `TIM2.SX`, `RESOURCE.CFG`, and at least one language file such as `ENGLISH.DAT`, `GERMAN.DAT`, `FRENCH.DAT`, or `SPANISH.DAT`) in `game/`, or pick the folder directly in the browser.
  - Sound effects work in folder mode. CD audio music is unavailable without a CD image.

You can switch between a CD image and a folder at any time using the **Source** button in the top bar.

## Play online (GitHub Pages)

You can run the web port directly in your browser without installing Rust or Node.js:

**<https://vorticoncmdr.github.io/re-tim2/>**

When prompted, select your local CD image (`.bin` + `.cue` or `.iso`, or drag and drop it onto the page) or your local game folder. Everything runs locally in your browser; no game files are uploaded.

You can append `?level=42` to jump straight to a puzzle (for example, `https://vorticoncmdr.github.io/re-tim2/game.html?level=42`).

## Run locally

Requirements:

- Node.js and npm
- Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `wasm-bindgen-cli` matching `Cargo.lock` (currently `0.2.130`: `cargo install wasm-bindgen-cli --version 0.2.130 --locked`)

Install dependencies, build the WebAssembly module, and start the local server:

```sh
npm ci
cargo fetch --locked
npm run build:wasm
npm run dev
```

Open `http://localhost:5173/game.html` (or the port Vite prints). Vite also prints a local network URL you can open on another computer or tablet on the same LAN.

Useful options:

- **Jump directly to a puzzle:** `http://localhost:5173/game.html?level=42`
- **Asset viewer:** `http://localhost:5173/viewer.html` (inspect sprites, animations, palettes, sounds, CD tracks, and levels)
- **Production build:** `npm run build` followed by `npm run preview`

## What is included

- All 206 original puzzles across Tutorial, Easy, Medium, Hard, Genius, and Head-to-Head tiers
- Workshop / Puzzle Maker with `.LEV` save and load
- 2-player Head-to-Head timed turns
- Professor Tim's Guided Tours
- Language switching for the language `.DAT` files present in your game source
- Two switchable interface modes (persisted in your browser):
  - **Classic 1994:** original 640×400 layout and controls
  - **Enhanced:** full-window playfield, multi-step undo/redo, previous-run ghost trails, searchable 206-puzzle browser, auto-saved per-puzzle drafts, trigger/zone overlay (air cones, laser paths, vision cones, power and RF links), alignment grid, zoom/pan, colorblind badges, separate SFX/music sliders, and replay/solution sharing

## Controls and gameplay notes

- Drag parts from the **Parts Bin** onto the playfield. Pre-placed puzzle parts are locked and cannot be moved, flipped, resized, or deleted.
- Click **Go** (or press `Space`) to run the simulation, and **Stop** to reset.
- **Connectors:**
  - **Belts and ropes:** select the belt or rope from the bin, then click the parts to connect (and any intermediate pulleys for ropes).
  - **Electrical parts:** move them close to an outlet to plug in automatically.
  - **Remote Control / RC Explosives:** placing a Remote Control immediately lets you click where to place its paired RC Explosives. Removing either half removes both.
- **Keyboard shortcuts:**
  - `Space` / `Enter`: Go / Stop
  - `Ctrl/Cmd+Z` / `Ctrl/Cmd+Shift+Z`: Undo / Redo (Enhanced mode)
  - `F` / `Y`: Flip horizontal / vertical
  - `Q` / `E`: Rotate
  - `+` / `-` (or drag edge handles): Resize walls, inclines, and conveyors
  - `Delete` / `Backspace`: Return selected part to the bin
  - `Shift` + hover: Show part details tooltip (Enhanced mode)
  - `Esc`: Cancel an active connection or paired placement

## Technical background and DOS reconstruction

This port is based on a byte-matching reconstruction of the original 1994 DOS C and assembly source code. If you are interested in the Borland C++ 4.0 rebuild instructions, verification details, executable segment layout, and address maps, see [reconstruction.md](reconstruction.md).

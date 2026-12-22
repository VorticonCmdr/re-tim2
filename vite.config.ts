import { defineConfig, type Plugin } from "vite";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

/**
 * Streams the original untouched files from `./game/*` at `/game/*`
 * in both `vite dev` and `vite preview`, with zero pre-extraction or copying.
 */
function serveOriginalGameFiles(): Plugin {
  const gameDir = path.resolve(process.cwd(), "game");

  const attach = (middlewares: any) => {
    // Enumerate loose files at request time. Archive and CD indices are read in the browser.
    middlewares.use("/viewer-files.json", (_req: any, res: any) => {
      res.setHeader("Content-Type", "application/json");
      const entries = fs.existsSync(gameDir) ? fs.readdirSync(gameDir, { withFileTypes: true }) : [];
      const files = entries
        .filter(f => f.isFile() && !f.name.startsWith("."))
        .map(f => [f.name, fs.statSync(path.join(gameDir, f.name)).size]);
      res.end(JSON.stringify(files));
    });
    // Auto-detect available server game sources (CD image and/or loose game folder).
    middlewares.use("/game-source.json", (_req: any, res: any) => {
      res.setHeader("Content-Type", "application/json");
      res.setHeader("Cache-Control", "no-store");
      const knownLangs = ["ENGLISH.DAT", "FRENCH.DAT", "GERMAN.DAT", "SPANISH.DAT"];
      const listFiles = (dir: string) =>
        fs.existsSync(dir)
          ? fs.readdirSync(dir, { withFileTypes: true }).filter(f => f.isFile() && !f.name.startsWith("."))
          : [];
      const looseEntries = listFiles(gameDir);
      const looseByUpper = new Map(looseEntries.map(f => [f.name.toUpperCase(), f.name]));
      const availableLooseLanguages = knownLangs.filter(l => looseByUpper.has(l));
      const hasLooseFiles =
        looseByUpper.has("RESOURCE.MAP") &&
        looseByUpper.has("RESOURCE.001") &&
        availableLooseLanguages.length > 0;

      // Search ./game/cd/ then ./game/ for a .bin+.cue pair or standalone .iso/.bin.
      let cdBin: string | null = null;
      let cdCue: string | null = null;
      let cdSize = 0;
      const cdCandidates = [
        { dir: path.join(gameDir, "cd"), urlPrefix: "/game/cd" },
        { dir: gameDir, urlPrefix: "/game" },
      ];
      for (const cand of cdCandidates) {
        const entries = listFiles(cand.dir);
        if (entries.length === 0) continue;
        const byUpper = new Map(entries.map(f => [f.name.toUpperCase(), f.name]));
        const cueEntry = entries.find(f => f.name.toLowerCase().endsWith(".cue"));
        let binName: string | null = null;
        let cueName: string | null = null;
        if (cueEntry) {
          cueName = cueEntry.name;
          try {
            const cueText = fs.readFileSync(path.join(cand.dir, cueName), "utf8");
            const fileMatch = /^\s*FILE\s+"?([^"\r\n]+?)"?\s+BINARY/im.exec(cueText);
            if (fileMatch) {
              const targetBase = path.basename(fileMatch[1]).toUpperCase();
              binName = byUpper.get(targetBase) ?? null;
            }
          } catch {
            // ignore unreadable cue
          }
          if (!binName) {
            binName = entries.find(f => f.name.toLowerCase().endsWith(".bin"))?.name ?? null;
          }
        }
        if (!binName) {
          binName = entries.find(f => /\.(iso|bin)$/i.test(f.name))?.name ?? null;
        }
        if (binName) {
          const full = path.join(cand.dir, binName);
          cdBin = `${cand.urlPrefix}/${encodeURIComponent(binName)}`;
          cdCue = cueName ? `${cand.urlPrefix}/${encodeURIComponent(cueName)}` : null;
          cdSize = fs.statSync(full).size;
          break;
        }
      }

      res.end(
        JSON.stringify({
          hasLooseFiles,
          availableLooseLanguages,
          hasCdImage: cdBin !== null,
          cdBin,
          cdCue,
          cdSize,
        })
      );
    });
    middlewares.use("/game", (req: any, res: any, next: any) => {
      const rawUrl = (req.url || "/").split("?")[0];
      const rel = decodeURIComponent(rawUrl).replace(/^\/+/, "");
      const filePath = path.resolve(gameDir, rel);
      // Prevent path traversal outside ./game.
      if (!filePath.startsWith(gameDir + path.sep)) {
        res.statusCode = 403;
        res.end("Forbidden");
        return;
      }
      if (!fs.existsSync(filePath) || !fs.statSync(filePath).isFile()) {
        return next();
      }
      const stat = fs.statSync(filePath);
      const total = stat.size;
      res.setHeader("Content-Type", "application/octet-stream");
      res.setHeader("Accept-Ranges", "bytes");
      res.setHeader("Cache-Control", "public, max-age=3600");

      const range = req.headers?.range;
      if (typeof range === "string" && range.startsWith("bytes=")) {
        const match = /^bytes=(\d*)-(\d*)$/.exec(range);
        if (match) {
          const start = match[1] ? Number(match[1]) : 0;
          const end = match[2] ? Math.min(Number(match[2]), total - 1) : total - 1;
          if (!Number.isNaN(start) && !Number.isNaN(end) && start >= 0 && start <= end && end < total) {
            res.statusCode = 206;
            res.setHeader("Content-Range", `bytes ${start}-${end}/${total}`);
            res.setHeader("Content-Length", String(end - start + 1));
            const stream = fs.createReadStream(filePath, { start, end, highWaterMark: 4 * 1024 * 1024 });
            res.once("close", () => stream.destroy());
            stream.pipe(res);
            return;
          }
          res.statusCode = 416;
          res.setHeader("Content-Range", `bytes */${total}`);
          res.end();
          return;
        }
      }

      res.setHeader("Content-Length", String(total));
      if (req.method === "HEAD") {
        res.end();
        return;
      }
      fs.createReadStream(filePath, { highWaterMark: 1024 * 1024 }).pipe(res);
    });
  };

  return {
    name: "serve-original-game-files",
    configureServer(server) {
      attach(server.middlewares);
    },
    configurePreviewServer(server) {
      attach(server.middlewares);
    },
  };
}

/**
 * Compresses `*.wasm` responses on the fly with gzip (cached by file mtime)
 * so both local and LAN clients download ~2 MB instead of the full uncompressed binary.
 */
function gzipWasmMiddleware(): Plugin {
  const rootDir = path.resolve(process.cwd());
  const cache = new Map<string, { mtimeMs: number; rawSize: number; gz: Buffer }>();

  const attach = (middlewares: any, isPreview: boolean) => {
    const baseDir = isPreview ? path.join(rootDir, "dist") : rootDir;
    middlewares.use((req: any, res: any, next: any) => {
      const rawUrl = (req.url || "/").split("?")[0];
      if (!rawUrl.endsWith(".wasm")) {
        return next();
      }
      const accept = String(req.headers["accept-encoding"] || "");
      if (!accept.includes("gzip")) {
        return next();
      }
      const rel = decodeURIComponent(rawUrl).replace(/^\/+/, "");
      const filePath = path.resolve(baseDir, rel);
      if (!filePath.startsWith(baseDir + path.sep) || !fs.existsSync(filePath)) {
        return next();
      }
      const stat = fs.statSync(filePath);
      if (!stat.isFile()) {
        return next();
      }
      let entry = cache.get(filePath);
      if (!entry || entry.mtimeMs !== stat.mtimeMs) {
        const raw = fs.readFileSync(filePath);
        entry = {
          mtimeMs: stat.mtimeMs,
          rawSize: raw.length,
          gz: zlib.gzipSync(raw, { level: 6 }),
        };
        cache.set(filePath, entry);
      }
      res.setHeader("Content-Type", "application/wasm");
      res.setHeader("Content-Encoding", "gzip");
      res.setHeader("Content-Length", String(entry.gz.length));
      res.setHeader("X-Uncompressed-Length", String(entry.rawSize));
      res.setHeader("Cache-Control", "no-cache");
      res.end(entry.gz);
    });
  };

  return {
    name: "gzip-wasm-middleware",
    configureServer(server) {
      attach(server.middlewares, false);
    },
    configurePreviewServer(server) {
      attach(server.middlewares, true);
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [serveOriginalGameFiles(), gzipWasmMiddleware()],
  server: {
    host: true,
    port: 5173,
    fs: {
      allow: [path.resolve(process.cwd())],
    },
  },
  preview: {
    host: true,
    port: 5173,
  },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        game: path.resolve(process.cwd(), "game.html"),
        viewer: path.resolve(process.cwd(), "viewer.html"),
        index: path.resolve(process.cwd(), "index.html"),
      },
    },
  },
});

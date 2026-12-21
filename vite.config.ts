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
      res.setHeader("Content-Type", "application/octet-stream");
      res.setHeader("Content-Length", String(stat.size));
      res.setHeader("Cache-Control", "public, max-age=3600");
      fs.createReadStream(filePath).pipe(res);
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
        index: path.resolve(process.cwd(), "index.html"),
      },
    },
  },
});

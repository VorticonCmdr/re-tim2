import { defineConfig, type Plugin } from "vite";
import fs from "node:fs";
import path from "node:path";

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

export default defineConfig({
  plugins: [serveOriginalGameFiles()],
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

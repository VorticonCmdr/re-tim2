// Use the project's CLI or the matching copy already installed by wasm-pack.
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { join } from "node:path";
import { readdirSync, readFileSync, existsSync } from "node:fs";

const version = readFileSync("Cargo.lock", "utf8").match(/name = "wasm-bindgen"\s+version = "([^"]+)"/)[1];
const candidates = ["wasm-bindgen"];
for (const cache of [
  process.env.XDG_CACHE_HOME,
  join(homedir(), ".cache"),
  join(homedir(), "Library/Caches"),
]) {
  if (!cache) continue;
  const dir = join(cache, ".wasm-pack");
  if (existsSync(dir))
    for (const d of readdirSync(dir).filter((s) => s.startsWith("wasm-bindgen-"))) {
      candidates.push(join(dir, d, "wasm-bindgen"));
    }
}
const cli = candidates.find(
  (bin) => spawnSync(bin, ["--version"], { encoding: "utf8" }).stdout?.trim() === "wasm-bindgen " + version,
);
if (!cli) throw Error("Install wasm-bindgen-cli version " + version);
process.exit(spawnSync(cli, process.argv.slice(2), { stdio: "inherit" }).status ?? 1);

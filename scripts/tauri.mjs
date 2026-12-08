// Runs the local Tauri CLI with Cargo available on Windows and Unix-like systems.
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const cli = join(root, "node_modules", ".bin", process.platform === "win32" ? "tauri.cmd" : "tauri");
const environment = {
  ...process.env,
  PATH: `${join(homedir(), ".cargo", "bin")}${delimiter}${process.env.PATH ?? ""}`,
};

const result = spawnSync(cli, process.argv.slice(2), {
  cwd: root,
  env: environment,
  shell: process.platform === "win32",
  stdio: "inherit",
});

if (result.error) {
  process.stderr.write(`${result.error.message}\n`);
}
process.exitCode = result.error ? 1 : result.status ?? 1;

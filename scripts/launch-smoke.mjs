// Starts the built Ybud executable, confirms it remains alive, and stops only that process.
import { spawn } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const executable = join(
  root,
  "src-tauri",
  "target",
  "release",
  process.platform === "win32" ? "ybud.exe" : "ybud",
);
const observationMilliseconds = 5_000;

/**
 * Waits for a bounded duration while the Tauri process starts.
 * @param {number} milliseconds - Duration to wait.
 * @returns {Promise<void>} A completed delay.
 */
function delay(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

const child = spawn(executable, [], {
  cwd: root,
  detached: false,
  stdio: ["ignore", "pipe", "pipe"],
});
let output = "";
child.stdout.on("data", (chunk) => {
  output += chunk.toString();
});
child.stderr.on("data", (chunk) => {
  output += chunk.toString();
});

await delay(observationMilliseconds);

if (child.exitCode !== null) {
  process.stderr.write(
    `Ybud exited during the ${observationMilliseconds} ms smoke window with code ${child.exitCode}.\n${output}`,
  );
  process.exitCode = 1;
} else {
  process.stdout.write(
    `PASS: Ybud process ${child.pid} remained running for ${observationMilliseconds} ms.\n`,
  );
  child.kill("SIGTERM");
  await new Promise((resolve) => child.once("exit", resolve));
}

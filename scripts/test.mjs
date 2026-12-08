// Runs the saved M2 foundation checks and writes test-results/latest.md.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const cargoBin = join(homedir(), ".cargo", "bin");
const npmCommand = process.platform === "win32" ? "npm.cmd" : "npm";
const pythonCommand = process.platform === "win32" ? "python" : "python3";
const environment = {
  ...process.env,
  PATH: `${cargoBin}${delimiter}${process.env.PATH ?? ""}`,
};

const checks = [
  { name: "Frontend type-check", command: npmCommand, args: ["run", "typecheck"] },
  { name: "Import UI tests", command: npmCommand, args: ["run", "test:import"] },
  { name: "Frontend production build", command: npmCommand, args: ["run", "build"] },
  {
    name: "Rust tests",
    command: process.platform === "win32" ? "cargo.exe" : "cargo",
    args: ["test", "--manifest-path", "src-tauri/Cargo.toml"],
  },
  {
    name: "Tauri Windows release build",
    command: npmCommand,
    args: ["run", "tauri", "build", "--", "--no-bundle"],
  },
  {
    name: "Local application launch smoke",
    command: process.execPath,
    args: ["scripts/launch-smoke.mjs"],
  },
  { name: "Documentation check", command: pythonCommand, args: ["scripts/check-docs.py"] },
];

/**
 * Runs one saved foundation check and captures its exact command output.
 * @param {{name: string, command: string, args: string[]}} check - Saved check definition.
 * @returns {{name: string, command: string, code: number, output: string}} Execution result.
 */
function runCheck(check) {
  const displayCommand = [check.command, ...check.args].join(" ");
  process.stdout.write(`\n> ${displayCommand}\n`);
  const result = spawnSync(check.command, check.args, {
    cwd: root,
    env: environment,
    encoding: "utf8",
    shell: process.platform === "win32" && check.command.endsWith(".cmd"),
  });
  const output = `${result.stdout ?? ""}${result.stderr ?? ""}`;
  process.stdout.write(output);
  if (result.error) {
    process.stderr.write(`${result.error.message}\n`);
  }
  return {
    name: check.name,
    command: displayCommand,
    code: result.error ? 1 : result.status ?? 1,
    output: result.error ? `${output}${result.error.message}` : output,
  };
}

const results = checks.map(runCheck);
const failures = results.filter((result) => result.code !== 0);
const reportLines = [
  "# Foundation check results",
  `Date: ${new Date().toISOString().slice(0, 10)}`,
  `Result: ${failures.length === 0 ? "PASS" : "FAIL"}`,
  `Commands: ${results.length} run, ${results.length - failures.length} passed, ${failures.length} failed`,
  "",
  "## Commands",
  ...results.map(
    (result) =>
      `- ${result.code === 0 ? "PASS" : "FAIL"}: \`${result.command}\` — ${result.name}`,
  ),
];

for (const result of results) {
  if (result.code !== 0) {
    reportLines.push("", `## ${result.name} failure`, "```text", result.output.trim(), "```");
  }
}

mkdirSync(join(root, "test-results"), { recursive: true });
writeFileSync(join(root, "test-results/latest.md"), `${reportLines.join("\n")}\n`, "utf8");
process.exitCode = failures.length === 0 ? 0 : 1;

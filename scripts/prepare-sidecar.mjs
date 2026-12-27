/**
 * 构建后台服务与命令行程序，并按 Tauri 要求的命名放入 binaries 目录。
 *
 * 用法：node scripts/prepare-sidecar.mjs [--release] [--target <三元组>]
 */
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const PROGRAMS = ["codex-auto-continue-daemon", "codex-auto-continue"];
const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const { values } = parseArgs({
  options: { release: { type: "boolean", default: false }, target: { type: "string" } },
});

const host = /host: (\S+)/.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }))?.[1];
const triple = values.target ?? host;
if (!triple) throw new Error("cannot determine the Rust target triple");

const args = ["build", ...PROGRAMS.flatMap((name) => ["-p", name])];
if (values.release) args.push("--release");
if (values.target) args.push("--target", values.target);
execFileSync("cargo", args, { cwd: root, stdio: "inherit" });

// 指定目标平台时，Cargo 会把产物放在以三元组命名的子目录中。
const output = join(
  root,
  "target",
  ...(values.target ? [values.target] : []),
  values.release ? "release" : "debug",
);
const destination = join(root, "apps/desktop/src-tauri/binaries");
const suffix = triple.includes("windows") ? ".exe" : "";
mkdirSync(destination, { recursive: true });
for (const name of PROGRAMS) {
  copyFileSync(join(output, name + suffix), join(destination, `${name}-${triple}${suffix}`));
}
console.log(`sidecars for ${triple} are ready`);

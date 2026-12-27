/**
 * 执行提交前的全部检查。
 *
 * 互不依赖的检查同时运行；Cargo 命令会争用同一个构建锁，因此依次执行。
 */
import { spawn } from "node:child_process";

const WEB_CHECKS = [
  "pnpm check:lines",
  "pnpm check:cycles",
  "pnpm check:unused",
  "pnpm format:check",
  "pnpm lint",
  "pnpm typecheck",
  "pnpm test",
];
const RUST_CHECKS = [
  "cargo fmt --all --check",
  "cargo clippy --workspace --all-targets -- -D warnings",
  "cargo test --workspace",
];

/** 运行一条命令，仅在失败时输出内容。返回是否成功。 */
function run(command) {
  return new Promise((resolve) => {
    const started = Date.now();
    const child = spawn(command, { shell: true });
    let output = "";
    child.stdout.on("data", (chunk) => (output += chunk));
    child.stderr.on("data", (chunk) => (output += chunk));
    child.on("close", (code) => {
      const seconds = ((Date.now() - started) / 1000).toFixed(1);
      console.log(`${code === 0 ? "pass" : "FAIL"}  ${command} (${seconds}s)`);
      if (code !== 0) console.error(output);
      resolve(code === 0);
    });
  });
}

async function runInOrder(commands) {
  let passed = true;
  for (const command of commands) passed = (await run(command)) && passed;
  return passed;
}

// 桌面壳在编译时需要前端产物和附带程序。
const prepared = await runInOrder(["pnpm build", "pnpm sidecar"]);
const results = await Promise.all([...WEB_CHECKS.map(run), runInOrder(RUST_CHECKS)]);
process.exit(prepared && results.every(Boolean) ? 0 : 1);

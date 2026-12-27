/**
 * 检查手写源代码的行数上限，空行与注释都计算在内。
 *
 * 同时限制单行长度，防止通过合并语句规避行数限制。
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

const MAX_LINES = 300;
const MAX_COLUMNS = 160;
const SOURCE = /\.(rs|ts|tsx|css|js|mjs|cjs|sh|sql)$/;

// 列出已跟踪与未跟踪的文件，并自动遵守 .gitignore，从而排除依赖、产物和参考项目。
const files = execFileSync("git", ["ls-files", "-co", "--exclude-standard"], { encoding: "utf8" })
  .split("\n")
  .filter((file) => SOURCE.test(file) && existsSync(file));

const problems = [];
for (const file of files) {
  const lines = readFileSync(file, "utf8").replace(/\n$/, "").split("\n");
  if (lines.length > MAX_LINES) {
    problems.push(`${file}: ${lines.length} lines (limit ${MAX_LINES})`);
  }
  lines.forEach((line, index) => {
    // 界面样式类名必须写在同一个字符串中，无法拆行。
    if (line.length > MAX_COLUMNS && !/^\s*"[^"]*",?$/.test(line) && !line.includes("className=")) {
      problems.push(`${file}:${index + 1}: ${line.length} columns (limit ${MAX_COLUMNS})`);
    }
  });
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`${files.length} source files are within ${MAX_LINES} lines`);

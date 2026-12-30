/** 读取项目版本号与更新日志，供发布脚本共用。 */
import { readFileSync } from "node:fs";

const CHANGELOGS = ["CHANGELOG.md", "CHANGELOG.zh-CN.md"];

export const REPOSITORY = "https://github.com/Snake-Konginchrist/codex-auto-continue";

/** 版本号以 Cargo.toml 为准，桌面端和命令行都从那里读取。 */
export function readVersion() {
  const manifest = readFileSync("Cargo.toml", "utf8");
  const version = /^\[workspace\.package\][^[]*?^version = "([^"]+)"/ms.exec(manifest)?.[1];
  if (!version) throw new Error("Cargo.toml has no workspace version");
  return version;
}

/** 取出更新日志中某个版本的正文；标题必须带有日期，否则视为尚未准备好发布。 */
function section(file, version) {
  const [, ...sections] = readFileSync(file, "utf8").split(/^## /m);
  const found = sections.find((text) => text.startsWith(`[${version}] - `));
  if (!found) throw new Error(`${file} has no dated section for ${version}`);
  const [heading, ...body] = found.split("\n");
  if (!/ - \d{4}-\d{2}-\d{2}$/.test(heading)) {
    throw new Error(`${file}: invalid date in "${heading}"`);
  }
  return body.join("\n").trim();
}

/** 单独成行的内容：列表项、标题、表格与引用。 */
const STARTS_BLOCK = /^\s*([-*+] |\d+\. |#|\||>)/;
/** 之后的文字不能接在同一行的内容：标题与表格。 */
const ENDS_BLOCK = /^\s*(#|\|)/;

/**
 * 把手动折行的文字接回一行。
 *
 * 普通文档会忽略段落中的换行，发布页却会原样显示，使句子从中间断开。代码块保持原样。
 */
export function joinWrappedLines(markdown) {
  const lines = [];
  let inCode = false;
  for (const line of markdown.split("\n")) {
    const isFence = line.trimStart().startsWith("```");
    const previous = lines.at(-1) ?? "";
    const continues =
      !inCode &&
      !isFence &&
      line.trim() !== "" &&
      previous.trim() !== "" &&
      !previous.trimStart().startsWith("```") &&
      !STARTS_BLOCK.test(line) &&
      !ENDS_BLOCK.test(previous);
    if (continues) lines[lines.length - 1] = `${previous.trimEnd()} ${line.trim()}`;
    else lines.push(line);
    if (isFence) inCode = !inCode;
  }
  return lines.join("\n");
}

/** 返回英文说明，同时确认所有语言的更新日志都已包含该版本。 */
export function readNotes(version) {
  const [notes] = CHANGELOGS.map((file) => section(file, version));
  return joinWrappedLines(notes);
}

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

/** 返回英文说明，同时确认所有语言的更新日志都已包含该版本。 */
export function readNotes(version) {
  const [notes] = CHANGELOGS.map((file) => section(file, version));
  return notes;
}

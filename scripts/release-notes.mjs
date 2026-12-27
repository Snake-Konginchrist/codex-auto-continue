/**
 * 核对版本号，并输出该版本的发布说明。
 *
 * 用法：node scripts/release-notes.mjs [标签]
 *
 * 版本号以 Cargo.toml 为准，桌面端和命令行都从那里读取。标签或更新日志与它不一致时报错，
 * 避免发布名称与应用内显示的版本不同。省略标签时只核对更新日志。
 */
import { readFileSync } from "node:fs";

const CHANGELOGS = ["CHANGELOG.md", "CHANGELOG.zh-CN.md"];

function fail(message) {
  console.error(message);
  process.exit(1);
}

/** 取出更新日志中某个版本的正文；标题必须带有日期，否则视为尚未准备好发布。 */
function section(file, version) {
  const [, ...sections] = readFileSync(file, "utf8").split(/^## /m);
  const found = sections.find((text) => text.startsWith(`[${version}] - `));
  if (!found) fail(`${file} has no dated section for ${version}`);
  const [heading, ...body] = found.split("\n");
  if (!/ - \d{4}-\d{2}-\d{2}$/.test(heading)) fail(`${file}: invalid date in "${heading}"`);
  return body.join("\n").trim();
}

const version = /^\[workspace\.package\][^[]*?^version = "([^"]+)"/ms.exec(
  readFileSync("Cargo.toml", "utf8"),
)?.[1];
if (!version) fail("Cargo.toml has no workspace version");

const tag = process.argv[2];
if (tag && tag !== `v${version}`) fail(`Tag ${tag} does not match version ${version}`);

const [notes] = CHANGELOGS.map((file) => section(file, version));
console.log(notes);

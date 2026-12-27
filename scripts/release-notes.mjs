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
const REPOSITORY = "https://github.com/Snake-Konginchrist/codex-auto-continue";

// 发布页统一使用英文；文件名与 Tauri 的产物一致，空格已由发布流程替换为点。
const INSTALLERS = [
  ["macOS (Apple silicon)", "aarch64.dmg"],
  ["macOS (Intel)", "x64.dmg"],
  ["Windows (x64)", "x64-setup.exe"],
  ["Linux (x64, Debian and Ubuntu)", "amd64.deb"],
  ["Linux (x64, other)", "amd64.AppImage"],
];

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

/** 安装包下载表与首次打开的说明。 */
function downloads(version) {
  const rows = INSTALLERS.map(([system, suffix]) => {
    const file = `Codex.Auto.Continue_${version}_${suffix}`;
    return `| ${system} | [${file}](${REPOSITORY}/releases/download/v${version}/${file}) |`;
  });
  return `## Downloads

| System | File |
| --- | --- |
${rows.join("\n")}

The installers are not notarized by Apple or signed for Windows, so your system warns you the first time.
See [how to open them](${REPOSITORY}/blob/v${version}/README.md#install) and
[what has been tested](${REPOSITORY}/blob/v${version}/docs/compatibility/matrix.md).
Checksums are in \`SHA256SUMS\`.`;
}

const version = /^\[workspace\.package\][^[]*?^version = "([^"]+)"/ms.exec(
  readFileSync("Cargo.toml", "utf8"),
)?.[1];
if (!version) fail("Cargo.toml has no workspace version");

const tag = process.argv[2];
if (tag && tag !== `v${version}`) fail(`Tag ${tag} does not match version ${version}`);

const [notes] = CHANGELOGS.map((file) => section(file, version));
const changelog = `**Full changelog**: ${REPOSITORY}/blob/v${version}/CHANGELOG.md`;
console.log([notes, downloads(version), changelog].join("\n\n"));

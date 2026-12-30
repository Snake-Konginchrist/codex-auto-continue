/**
 * 核对版本号，并输出该版本的发布说明。
 *
 * 用法：node scripts/release-notes.mjs [标签]
 *
 * 标签或更新日志与 Cargo.toml 中的版本号不一致时报错，避免发布名称与应用内显示的版本不同。
 * 省略标签时只核对更新日志。
 */
import { joinWrappedLines, readNotes, readVersion, REPOSITORY } from "./changelog.mjs";

// 发布页统一使用英文；文件名由 collect-release.mjs 决定。
const INSTALLERS = [
  ["macOS (Apple silicon)", "aarch64.dmg"],
  ["macOS (Intel)", "x64.dmg"],
  ["Windows (x64)", "x64-setup.exe"],
  ["Linux (x64, Debian and Ubuntu)", "amd64.deb"],
  ["Linux (x64, Fedora and openSUSE)", "x86_64.rpm"],
  ["Linux (x64, other)", "amd64.AppImage"],
];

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

The macOS app is signed and notarized. The Windows installer is not signed, so Windows warns you the
first time. See [how to install](${REPOSITORY}/blob/v${version}/README.md#install) and
[what has been tested](${REPOSITORY}/blob/v${version}/docs/compatibility/matrix.md).
Checksums are in \`SHA256SUMS\`. The \`.app.tar.gz\` files and \`latest.json\` are used by the updater.`;
}

const version = readVersion();
const tag = process.argv[2];
if (tag && tag !== `v${version}`) throw new Error(`Tag ${tag} does not match version ${version}`);

const changelog = `**Full changelog**: ${REPOSITORY}/blob/v${version}/CHANGELOG.md`;
console.log([readNotes(version), joinWrappedLines(downloads(version)), changelog].join("\n\n"));

/**
 * 汇总各平台的产物，生成可以直接上传到发布页的文件。
 *
 * 用法：node scripts/collect-release.mjs <产物目录> <输出目录>
 *
 * 产物目录下每个子目录对应一次打包任务，其中保留 `target` 之下的目录结构。除安装包外，还会生成校验和，以及应用检查更新时读取的
 * latest.json。缺少任何一个平台都会报错：不完整的 latest.json 会使该平台的用户收不到更新。
 */
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { readNotes, readVersion, REPOSITORY } from "./changelog.mjs";

/**
 * `suffix` 是发布后的文件名结尾，`platform` 是 latest.json 中的平台名称；没有后者的只供手动下载。
 * 两种 macOS 更新包原本同名，因此统一重新命名。
 */
const ASSETS = [
  { from: "macos/aarch64-apple-darwin/release/bundle/dmg", ext: ".dmg", suffix: "aarch64.dmg" },
  { from: "macos/x86_64-apple-darwin/release/bundle/dmg", ext: ".dmg", suffix: "x64.dmg" },
  {
    from: "macos/aarch64-apple-darwin/release/bundle/macos",
    ext: ".app.tar.gz",
    suffix: "aarch64.app.tar.gz",
    platform: "darwin-aarch64",
  },
  {
    from: "macos/x86_64-apple-darwin/release/bundle/macos",
    ext: ".app.tar.gz",
    suffix: "x64.app.tar.gz",
    platform: "darwin-x86_64",
  },
  {
    from: "windows-x64/x86_64-pc-windows-msvc/release/bundle/nsis",
    ext: "-setup.exe",
    suffix: "x64-setup.exe",
    platform: "windows-x86_64",
  },
  {
    from: "linux-x64/x86_64-unknown-linux-gnu/release/bundle/appimage",
    ext: ".AppImage",
    suffix: "amd64.AppImage",
    platform: "linux-x86_64",
  },
  {
    from: "linux-x64/x86_64-unknown-linux-gnu/release/bundle/deb",
    ext: ".deb",
    suffix: "amd64.deb",
    platform: "linux-x86_64-deb",
  },
  {
    from: "linux-x64/x86_64-unknown-linux-gnu/release/bundle/rpm",
    ext: ".rpm",
    suffix: "x86_64.rpm",
    platform: "linux-x86_64-rpm",
  },
];

const [source, output] = process.argv.slice(2);
if (!source || !output) throw new Error("usage: collect-release.mjs <artifacts> <output>");
const version = readVersion();
mkdirSync(output, { recursive: true });

const platforms = {};
for (const { from, ext, suffix, platform } of ASSETS) {
  const directory = join(source, from);
  const found = readdirSync(directory).filter((name) => name.endsWith(ext));
  if (found.length !== 1) throw new Error(`expected one ${ext} in ${directory}: ${found}`);
  const file = join(directory, found[0]);
  // GitHub 会把文件名中的空格换成点，这里提前统一。
  const name = `Codex.Auto.Continue_${version}_${suffix}`;
  copyFileSync(file, join(output, name));
  if (platform) {
    platforms[platform] = {
      signature: readFileSync(`${file}.sig`, "utf8").trim(),
      url: `${REPOSITORY}/releases/download/v${version}/${name}`,
    };
  }
}

const manifest = {
  version,
  notes: readNotes(version),
  pub_date: new Date().toISOString(),
  platforms,
};
writeFileSync(join(output, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);

const sums = readdirSync(output)
  .sort()
  .map((name) => {
    const digest = createHash("sha256")
      .update(readFileSync(join(output, name)))
      .digest("hex");
    return `${digest}  ${name}\n`;
  });
writeFileSync(join(output, "SHA256SUMS"), sums.join(""));
console.log(`${sums.length} files are ready in ${output}`);

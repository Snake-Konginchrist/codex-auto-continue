/** 作者与项目的公开信息。允许打开的地址还需要在 `src-tauri/capabilities` 中登记。 */

export const AUTHOR = "斯黄 (Snake-Konginchrist)";

const PROJECT = "https://github.com/Snake-Konginchrist/codex-auto-continue";

/** 按用户最可能需要的顺序排列。 */
export const LINKS = [
  { id: "feedback", url: `${PROJECT}/issues` },
  { id: "kofi", url: "https://ko-fi.com/snake_konginchrist" },
  { id: "coffee", url: "https://www.buymeacoffee.com/snakekongin" },
  { id: "website", url: "https://snakekongin.com" },
  { id: "github", url: "https://github.com/Snake-Konginchrist" },
  { id: "source", url: PROJECT },
] as const;

/** 作者与项目的公开信息。允许打开的地址还需要在 `src-tauri/capabilities` 中登记。 */

export const AUTHOR = "斯黄 (Snake-Konginchrist)";

const PROJECT = "https://github.com/Snake-Konginchrist/codex-auto-continue";

/** 按用户最可能需要的顺序排列。赞赏方式放在最后，与页面末尾的微信赞赏码相邻。 */
export const LINKS = [
  { id: "feedback", url: `${PROJECT}/issues` },
  { id: "website", url: "https://snakekongin.com" },
  { id: "github", url: "https://github.com/Snake-Konginchrist" },
  { id: "source", url: PROJECT },
  { id: "kofi", url: "https://ko-fi.com/snakekongin" },
  { id: "coffee", url: "https://www.buymeacoffee.com/snakekongin" },
] as const;

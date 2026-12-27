/** 前端模块的依赖规则。 */
module.exports = {
  forbidden: [
    { name: "no-circular", severity: "error", from: {}, to: { circular: true } },
    {
      name: "packages-stay-independent",
      comment: "共享包不得依赖应用代码",
      severity: "error",
      from: { path: "^packages/" },
      to: { path: "^apps/" },
    },
    {
      name: "only-api-touches-tauri",
      comment: "界面通过 src/api 使用桌面能力",
      severity: "error",
      from: { path: "^apps/desktop/src/", pathNot: "^apps/desktop/src/api/" },
      to: { path: "@tauri-apps" },
    },
  ],
  options: {
    doNotFollow: { path: "node_modules" },
    exclude: { path: "(dist|src-tauri)/" },
    tsPreCompilationDeps: true,
    tsConfig: { fileName: "tsconfig.base.json" },
  },
};

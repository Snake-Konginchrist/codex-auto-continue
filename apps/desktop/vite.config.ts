import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  // 端口必须与 tauri.conf.json 中的 devUrl 一致。
  server: { port: 1420, strictPort: true },
});

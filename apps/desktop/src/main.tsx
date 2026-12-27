import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { setupI18n } from "./i18n";
import "./index.css";

const root = document.getElementById("root");
if (!root) throw new Error("missing #root element");

setupI18n();

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

// the design system first, then what the page itself needs
import "./design.css";
import "./page.css";
import { App } from "./App";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

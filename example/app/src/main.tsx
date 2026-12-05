import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

// the design system is the only CSS of the application
import "./design.css";
import { App } from "./App";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

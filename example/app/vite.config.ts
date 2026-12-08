import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

import { kachi } from "../../npm/kachi/readers/vite.mjs";

export default defineConfig({
  plugins: [
    // writes src/design.css and src/design.ts from ../design, at the start and at each change;
    // kachi is the one of this repository here (mise run wasm builds it): an application would have it installed
    kachi({ design: "../design", out: "src" }),
    react(),
  ],
});

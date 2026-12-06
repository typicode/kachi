import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

import { kachi } from "../../readers/vite.mjs";

export default defineConfig({
  plugins: [
    // writes src/design.css and src/design.ts from ../design, at the start and at each change;
    // kachi is run from its sources here: an application would have it installed
    kachi({ design: "../design", out: "src", command: ["cargo", "run", "-q", "--manifest-path", "../../Cargo.toml", "--"] }),
    react(),
  ],
});

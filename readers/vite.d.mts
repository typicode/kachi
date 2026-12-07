import type { Plugin } from "vite";

export type Options = {
  /** The folder of the design system. */
  design: string;
  /** The folder design.css and design.ts are written in. */
  out: string;
  /** How kachi is started, as a program and its first arguments. Without it, the kachi of this package. */
  command?: string[];
};

/** Writes design.css and design.ts, and throws kachi's errors. */
export function generate(options: Options): void;

/** The Vite plugin: runs kachi at the start, and again when a CSS file of the design system changes. */
export function kachi(options: Options): Plugin;

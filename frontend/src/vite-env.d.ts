/// <reference types="vite/client" />

declare module "pdfjs-dist/webpack.mjs" {
  const pdfjsLib: typeof import("pdfjs-dist");
  export = pdfjsLib;
}

declare module "he" {
  export function decode(text: string): string;
  export function encode(text: string): string;
}

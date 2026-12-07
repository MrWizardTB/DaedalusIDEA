import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8");

             const css = read("style.css").replace(/\/\*[\s\S]*?\*\//g, "");

             test("body has a font", () => {
               assert.match(css, /body\s*\{[^}]*font-family\s*:[^;]+;/);
             });

             test("done items are crossed out", () => {
               assert.match(css, /\.done\s*\{[^}]*text-decoration\s*:\s*line-through/);
             });

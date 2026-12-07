import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8");

             test("heading", () => {
               assert.match(read("index.html"), /<h1>\s*My reading list\s*<\/h1>/i);
             });

             test("three books, the last done", () => {
               const html = read("index.html");
               const list = html.match(/<ul[^>]*id="books"[^>]*>([\s\S]*?)<\/ul>/i);
               assert.ok(list, 'no <ul id="books">');
               const items = list[1].match(/<li\b[^>]*>/gi) ?? [];
               assert.equal(items.length, 3);
               assert.match(items[2], /class="done"/);
             });

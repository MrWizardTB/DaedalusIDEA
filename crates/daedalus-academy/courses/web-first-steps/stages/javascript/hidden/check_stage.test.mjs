import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (f) => readFileSync(new URL(f, import.meta.url), "utf8");

             import { addBook, toggle, remaining } from "./app.js";

             test("addBook returns a new list", () => {
               const before = [];
               const after = addBook(before, "Dune");
               assert.deepEqual(after, [{ title: "Dune", done: false }]);
               assert.equal(before.length, 0);
             });

             test("toggle flips one book", () => {
               const books = [{ title: "A", done: false }, { title: "B", done: false }];
               const t = toggle(books, 1);
               assert.equal(t[1].done, true);
               assert.equal(t[0].done, false);
               assert.equal(books[1].done, false);
               assert.equal(remaining(t), 1);
             });

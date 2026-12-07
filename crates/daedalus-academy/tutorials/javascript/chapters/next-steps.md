# Where to Go Next

You now know the core of JavaScript: values and types, control flow, functions and closures, arrays and objects, classes, errors, asynchronous code, modules and the DOM. Here is a small program that uses many of them together:

```javascript run
class Library {
  #books = new Map();

  add(title, author, year) {
    this.#books.set(title, { title, author, year, loans: 0 });
    return this;
  }

  lend(title) {
    const book = this.#books.get(title);
    if (!book) throw new Error(`no book called "${title}"`);
    book.loans++;
  }

  report() {
    return [...this.#books.values()]
      .toSorted((a, b) => b.loans - a.loans || a.year - b.year)
      .map(({ title, loans }) => `${title.padEnd(26)} ${loans} loan(s)`);
  }
}

const lib = new Library()
  .add("Dune", "Herbert", 1965)
  .add("Neuromancer", "Gibson", 1984)
  .add("The Left Hand of Darkness", "Le Guin", 1969);

for (const t of ["Dune", "Neuromancer", "Dune", "Snow Crash"]) {
  try {
    lib.lend(t);
  } catch (err) {
    console.log("skipped:", err.message);
  }
}
console.log(lib.report().join("\n"));
```

```output
skipped: no book called "Snow Crash"
Dune                       2 loan(s)
Neuromancer                1 loan(s)
The Left Hand of Darkness  0 loan(s)
```

## Practice ideas

- A to-do list page that keeps its items in `localStorage`.
- A command-line quiz in Node.js that reads questions from a JSON file.
- A weather page that uses `fetch` with a free weather API.

## Where JavaScript goes from here

| Area | Tools to explore |
|---|---|
| Types | **TypeScript** adds static types on top of JavaScript |
| User interfaces | React, Vue, Svelte, Solid |
| Servers | Node.js with Express or Fastify; Deno; Bun |
| Testing | `node --test`, Vitest, Playwright |
| Desktop and mobile | Electron, Tauri, React Native |

## Good habits

- Use `const` by default, `===` always, and `async`/`await` for asynchronous code.
- Keep functions small and give them clear names.
- Read error messages carefully: they say what went wrong and on which line.

```quiz
? Which language adds static types to JavaScript?
* TypeScript
- Java
- CoffeeScript

? Which browser feature keeps data after the browser is closed?
* localStorage
- sessionStorage only
- A global variable
```

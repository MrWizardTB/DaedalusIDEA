# Modules

As programs grow, you split them into **modules**: files that `export` what other files may use and `import` what they need.

## Exporting and importing

```javascript
// math.js
export const PI = 3.14159;
export function area(r) {
  return PI * r * r;
}
export default function circumference(r) {
  return 2 * PI * r;
}
```

```javascript
// main.js
import circumference, { area, PI as pi } from "./math.js";

console.log(area(2), circumference(1), pi);
```

| Form | Meaning |
|---|---|
| `export function f` | A *named* export |
| `export default ...` | The module's one *default* export |
| `import { f } from "./m.js"` | Import a named export |
| `import g from "./m.js"` | Import the default export under any name |
| `import { f as h }` | Rename on import |
| `import * as m from "./m.js"` | Everything, as properties of `m` |

Each module has its own scope: nothing leaks out unless it is exported.

## Built-in modules in Node.js

Node.js ships modules for files, paths, operating-system details and more, imported with the `node:` prefix:

```javascript run
import { basename, extname, join } from "node:path";
import { EOL } from "node:os";

const file = join("projects", "site", "index.html");
console.log(file.replaceAll("\\", "/"));
console.log(basename(file), extname(file));
console.log(EOL === "\n" || EOL === "\r\n");
```

```output
projects/site/index.html
index.html .html
true
```

## Reading and writing files

```javascript run
import { writeFile, readFile, rm } from "node:fs/promises";

await writeFile("note.txt", "Modules keep code tidy.\n");
const text = await readFile("note.txt", "utf8");
console.log(text.trim(), text.length);
await rm("note.txt");
```

```output
Modules keep code tidy. 24
```

Modules allow `await` at the top level, outside any function.

## Modules in the browser

```html
<script type="module" src="main.js"></script>
```

Browser modules need `type="module"`, and are always loaded as if they had `defer`.

## Packages

**npm** installs packages written by others into `node_modules`. They are listed in `package.json`:

```bash
npm init -y
npm install lodash
```

```javascript
import _ from "lodash";
console.log(_.chunk([1, 2, 3, 4], 2));
```

```quiz
? How many default exports can a module have?
* One
- Any number
- None

? Which import brings in a named export called `area`?
* import { area } from "./math.js";
- import area from "./math.js";
- require area from "./math.js";

? What attribute do browser scripts need to use `import`?
* type="module"
- async
- import="true"
```

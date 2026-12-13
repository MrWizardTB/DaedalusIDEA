# Modules and tsconfig

## Modules

Each file is a module. `export` makes something available; `import` brings it in:

```ts
// math.ts
export const TAU = Math.PI * 2;
export function circleArea(r: number): number {
  return (TAU / 2) * r * r;
}
export default function round2(n: number): number {
  return Math.round(n * 100) / 100;
}

// main.ts
import round2, { circleArea, TAU } from "./math.js";
import type { User } from "./types.js";   // types only: erased completely

console.log(round2(circleArea(1)), TAU);
```

`import type` imports only types, so the import disappears from the emitted JavaScript. With modern Node ESM, import paths end in `.js` even though the source file is `.ts`.

## tsconfig.json

`tsc --init` creates a `tsconfig.json`. A good modern starting point:

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "outDir": "dist",
    "rootDir": "src",
    "sourceMap": true,
    "skipLibCheck": true
  },
  "include": ["src"]
}
```

| Option | Does |
|---|---|
| `strict` | turns on all the strict checks (always use it) |
| `noUncheckedIndexedAccess` | `arr[i]` has type `T \| undefined`, catching out-of-range reads |
| `target` | which JavaScript version to emit |
| `module` | which module system to emit |
| `outDir` / `rootDir` | where the output goes / where the sources are |

## noUncheckedIndexedAccess in action

```typescript run
const colors = ["red", "green"];
const third = colors[2];               // string | undefined with the option on
console.log(third?.toUpperCase() ?? "no third colour");

const counts: Record<string, number> = { a: 1 };
const b = counts["b"] ?? 0;
console.log(b + 1);
```

```output
no third colour
1
```

## Declaration files

Libraries written in JavaScript describe their types in `.d.ts` files. Many come with types; for others, install them from DefinitelyTyped: `npm install -D @types/lodash`.

## A typical workflow

```bash
npm init -y
npm install -D typescript @types/node
npx tsc --init
npx tsc --watch        # re-check and emit on every save
node dist/main.js
```

Bundlers and frameworks (Vite, Next.js, esbuild) strip types themselves for speed; run `tsc --noEmit` in CI to type-check.

```quiz
? What does `import type { User }` do?
* Imports only the type, and is removed from the emitted JavaScript
- Imports User as a value
- Creates a new type called User

? Which option should every new project turn on?
- skipLibCheck
* strict
- sourceMap

? Where do types for a plain-JavaScript library usually come from?
* Its own .d.ts files or an @types/ package
- tsc writes them automatically
- They are not needed
```

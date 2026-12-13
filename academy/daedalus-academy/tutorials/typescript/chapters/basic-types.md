# Basic Types and Inference

```typescript run
let title: string = "Labyrinth";
let pages: number = 412;          // integers and decimals share one type
let inStock: boolean = true;
let big: bigint = 9007199254740993n;
let nothing: null = null;
let missing: undefined = undefined;

console.log(title, pages, inStock, big, nothing, missing);
```

```output
Labyrinth 412 true 9007199254740993n null undefined
```

## Inference

You rarely need to write the type of a variable: TypeScript infers it from the value. Annotate function parameters and public APIs; let inference handle the rest.

```typescript run
let count = 10;            // inferred: number
const greeting = "hello";  // inferred: the literal type "hello"
const ratio = count / 4;   // number

console.log(typeof count, typeof greeting, ratio);
```

```output
number string 2.5
```

Once inferred, the type sticks:

```ts
let count = 10;
count = "ten";   // error: Type 'string' is not assignable to type 'number'
```

## any and unknown

`any` switches type checking off for a value: anything goes, and mistakes slip through. `unknown` is the safe alternative: it accepts any value, but you must check what it is before using it.

```typescript run
function describe(value: unknown): string {
  if (typeof value === "string") return `a string of length ${value.length}`;
  if (typeof value === "number") return `the number ${value.toFixed(1)}`;
  return "something else";
}

console.log(describe("maze"));
console.log(describe(3.14159));
console.log(describe([1, 2]));
```

```output
a string of length 4
the number 3.1
something else
```

```ts
const v: unknown = "maze";
v.length;   // error: 'v' is of type 'unknown'
```

## Strict mode

Turn on `"strict": true` in `tsconfig.json`. Among other checks, it makes `null` and `undefined` separate types, so you cannot forget that a value might be missing:

```ts
let name: string = null;          // error with strict on
let maybe: string | null = null;  // fine: null is allowed explicitly
```

## void and never

`void` is the return type of functions that return nothing. `never` is the type of something that cannot happen, such as a function that always throws.

```typescript run
function log(msg: string): void {
  console.log(`[log] ${msg}`);
}

function fail(msg: string): never {
  throw new Error(msg);
}

log("starting");
try {
  fail("boom");
} catch (e) {
  console.log("caught", (e as Error).message);
}
```

```output
[log] starting
caught boom
```

```quiz
? What type does `let n = 5;` give n?
* number
- any
- int

? What is the difference between any and unknown?
* unknown must be checked before use; any disables checking
- There is none
- unknown only holds undefined

? What does strict mode do with null?
- Forbids null entirely
* Makes null a separate type that must be allowed explicitly
- Converts null to 0
```

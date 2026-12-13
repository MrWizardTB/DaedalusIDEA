# Generics

A generic function or type takes a **type parameter**, written in angle brackets. It works for many types while keeping the link between input and output types.

```typescript run
function first<T>(items: T[]): T | undefined {
  return items[0];
}

const n = first([10, 20, 30]);        // T = number, so n: number | undefined
const s = first(["a", "b"]);          // T = string
console.log(n, s?.toUpperCase());
```

```output
10 A
```

Without generics you would write `first(items: any[]): any`, and lose the type of the result.

## Several type parameters

```typescript run
function mapValues<K extends string, A, B>(obj: Record<K, A>, f: (a: A) => B): Record<K, B> {
  const out = {} as Record<K, B>;
  for (const key in obj) out[key] = f(obj[key]);
  return out;
}

const prices = { tea: 2.5, jam: 4 };
const labels = mapValues(prices, (p) => `$${p.toFixed(2)}`);
console.log(labels);
```

```output
{ tea: '$2.50', jam: '$4.00' }
```

## Constraints

`T extends X` limits what `T` may be, so the function can use what `X` guarantees:

```typescript run
function longest<T extends { length: number }>(a: T, b: T): T {
  return a.length >= b.length ? a : b;
}

console.log(longest("maze", "labyrinth"));
console.log(longest([1, 2, 3], [4]));
// longest(10, 20);   // error: number has no length
```

```output
labyrinth
[ 1, 2, 3 ]
```

## Generic types and classes

```typescript run
interface Result<T, E = string> {      // E has a default
  ok: boolean;
  value?: T;
  error?: E;
}

function parseAge(text: string): Result<number> {
  const n = Number(text);
  return Number.isInteger(n) && n >= 0 ? { ok: true, value: n } : { ok: false, error: `bad age: ${text}` };
}

class Stack<T> {
  #items: T[] = [];
  push(item: T): void { this.#items.push(item); }
  pop(): T | undefined { return this.#items.pop(); }
  get size(): number { return this.#items.length; }
}

console.log(parseAge("36"), parseAge("abc"));
const stack = new Stack<string>();
stack.push("a");
stack.push("b");
console.log(stack.pop(), stack.size);
```

```output
{ ok: true, value: 36 } { ok: false, error: 'bad age: abc' }
b 1
```

## keyof in a constraint

`K extends keyof T` means "one of T's property names", which makes property access type-safe:

```typescript run
function pluck<T, K extends keyof T>(items: T[], key: K): T[K][] {
  return items.map((item) => item[key]);
}

const books = [
  { title: "Dune", year: 1965 },
  { title: "Emma", year: 1815 },
];
const years = pluck(books, "year");     // number[]
console.log(years, pluck(books, "title"));
// pluck(books, "author");               // error: not a key of the book type
```

```output
[ 1965, 1815 ] [ 'Dune', 'Emma' ]
```

```quiz
? What does `<T>` in `function first<T>(items: T[]): T` do?
* Declares a type parameter that links the input and output types
- Makes the function return any
- Limits the function to one call

? What does `T extends { length: number }` mean?
- T must be a string
* T can be any type that has a numeric length property
- T must be an array

? What is `T[K]` when K is "year" and T is { title: string; year: number }?
* number
- string
- "year"
```

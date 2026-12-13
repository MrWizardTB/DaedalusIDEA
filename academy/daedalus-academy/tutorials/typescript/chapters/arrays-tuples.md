# Arrays, Tuples and Objects

## Arrays

```typescript run
const scores: number[] = [90, 72, 85];
const names: Array<string> = ["Ada", "Alan"];   // the same idea, generic syntax
scores.push(64);
// scores.push("ten");   // error: string is not a number

const total = scores.reduce((sum, s) => sum + s, 0);
console.log(scores.length, total, names.join(" & "));
```

```output
4 311 Ada & Alan
```

`readonly number[]` (or `ReadonlyArray<number>`) forbids `push`, `pop` and assignment to elements.

## Tuples

A tuple is an array with a fixed length and a type for each position:

```typescript run
const point: [number, number] = [3, 4];
const entry: [string, number] = ["age", 36];
const [key, value] = entry;

function minMax(values: number[]): [min: number, max: number] {
  return [Math.min(...values), Math.max(...values)];
}

const [lo, hi] = minMax([8, 3, 12, 5]);
console.log(point[0] + point[1], key, value, lo, hi);
```

```output
7 age 36 3 12
```

## Object types

Describe the shape of an object inline. `?` marks an optional property and `readonly` a property that cannot be reassigned:

```typescript run
const book: { readonly title: string; pages: number; subtitle?: string } = {
  title: "Dune",
  pages: 412,
};

book.pages = 896;
// book.title = "Emma";   // error: title is read-only
console.log(book.title, book.pages, book.subtitle ?? "(no subtitle)");
```

```output
Dune 896 (no subtitle)
```

## Structural typing

TypeScript compares types by their **shape**, not their name. Any object with the right properties fits:

```typescript run
function label(p: { name: string; age: number }): string {
  return `${p.name} (${p.age})`;
}

const ada = { name: "Ada", age: 36, field: "maths" };   // extra properties are fine here
console.log(label(ada));
```

```output
Ada (36)
```

![A value fits a type if it has the required properties](images/structural.svg)

Writing an object literal with an unknown property *directly* in the call is an error, because it is probably a typo: `label({ name: "Ada", age: 36, feild: "x" })`.

## Index signatures and Record

For objects used as dictionaries, with keys you do not know in advance:

```typescript run
const stock: Record<string, number> = { tea: 4, jam: 0 };
stock["honey"] = 7;

for (const [item, qty] of Object.entries(stock)) {
  console.log(`${item}: ${qty}`);
}
```

```output
tea: 4
jam: 0
honey: 7
```

```quiz
? What is a tuple type like [string, number]?
* An array with a fixed length and a type per position
- An array of strings or numbers in any order
- An object with two properties

? What does `subtitle?: string` mean?
- subtitle must be a string
* subtitle may be missing; if present it is a string
- subtitle is read-only

? How does TypeScript decide whether a value fits a type?
- By the class name
* By the shape: the properties it has
- By the order properties were declared in
```

# keyof, Mapped and Conditional Types

These features let you compute new types from old ones. You will use them less often than the earlier chapters, but they are behind every utility type.

## keyof and typeof

`keyof T` is the union of `T`'s property names. `typeof value` (in a type position) is the type of an existing value:

```typescript run
const settings = { theme: "dark", fontSize: 14, autosave: true };
type Settings = typeof settings;      // { theme: string; fontSize: number; autosave: boolean }
type SettingKey = keyof Settings;     // "theme" | "fontSize" | "autosave"

function get<K extends SettingKey>(key: K): Settings[K] {
  return settings[key];
}

const size = get("fontSize");         // number
console.log(size + 2, get("theme"));
```

```output
16 dark
```

## Mapped types

A mapped type builds an object type by looping over keys:

```typescript run
type Flags<T> = { [K in keyof T]: boolean };
type Getters<T> = { [K in keyof T as `get${Capitalize<string & K>}`]: () => T[K] };

interface Point { x: number; y: number }

const visible: Flags<Point> = { x: true, y: false };
const getters: Getters<Point> = { getX: () => 3, getY: () => 4 };
console.log(visible, getters.getX() + getters.getY());
```

```output
{ x: true, y: false } 7
```

`Partial<T>` is simply `{ [K in keyof T]?: T[K] }`.

## Template literal types

Types can be built from string patterns:

```typescript run
type Size = "sm" | "md" | "lg";
type Side = "top" | "bottom";
type MarginClass = `m-${Side}-${Size}`;   // 6 strings: "m-top-sm", "m-top-md", …

const classes: MarginClass[] = ["m-top-sm", "m-bottom-lg"];
// const bad: MarginClass = "m-left-sm";    // error: not one of the six
console.log(classes.join(" "));
```

```output
m-top-sm m-bottom-lg
```

## Conditional types

`T extends U ? X : Y` chooses a type based on another. With `infer`, it can pull a type out of a pattern:

```typescript run
type IsArray<T> = T extends unknown[] ? "array" : "not array";
type ElementOf<T> = T extends (infer E)[] ? E : never;
type Unwrap<T> = T extends Promise<infer V> ? V : T;

const a: IsArray<string[]> = "array";
const b: IsArray<number> = "not array";
const c: ElementOf<boolean[]> = true;
const d: Unwrap<Promise<number>> = 42;
console.log(a, b, c, d);
```

```output
array not array true 42
```

Conditional types are how `ReturnType`, `Awaited` and `NonNullable` are defined in TypeScript's own library.

```quiz
? What is `keyof { a: 1; b: 2 }`?
* "a" | "b"
- 1 | 2
- string

? What does `{ [K in keyof T]: boolean }` produce?
* An object type with T's keys, each of type boolean
- An array of booleans
- T unchanged

? What does `infer E` do inside a conditional type?
- Runs E at run time
* Captures part of the matched type as E
- Makes E optional
```

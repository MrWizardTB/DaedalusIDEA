# Union and Literal Types

## Unions

A **union** type `A | B` means "an A or a B":

```typescript run
function formatId(id: number | string): string {
  return typeof id === "number" ? `#${id.toString().padStart(5, "0")}` : id.toUpperCase();
}

console.log(formatId(42));
console.log(formatId("ab-7"));
```

```output
#00042
AB-7
```

You can only use what every member of the union has, until you check which one you have (the next chapter).

## Literal types

A literal type is a single exact value. Unions of literals replace magic strings with a checked list of allowed values:

```typescript run
type Direction = "up" | "down" | "left" | "right";
type Dice = 1 | 2 | 3 | 4 | 5 | 6;

function move(d: Direction, steps: Dice): string {
  return `moving ${d} by ${steps}`;
}

console.log(move("left", 3));
// move("forward", 3);   // error: "forward" is not a Direction
```

```output
moving left by 3
```

Many editors complete the allowed strings for you as you type.

## as const

`as const` makes TypeScript infer the narrowest literal types and makes the value read-only. It is a lightweight replacement for enums:

```typescript run
const ROLES = ["admin", "editor", "viewer"] as const;
type Role = (typeof ROLES)[number];   // "admin" | "editor" | "viewer"

function canEdit(role: Role): boolean {
  return role !== "viewer";
}

for (const r of ROLES) {
  console.log(r, canEdit(r));
}
```

```output
admin true
editor true
viewer false
```

## Discriminated unions

Give each member of a union a common property with a different literal value (a *tag*). Checking the tag tells TypeScript exactly which member you have:

```typescript run
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rect"; width: number; height: number }
  | { kind: "square"; side: number };

function area(s: Shape): number {
  switch (s.kind) {
    case "circle":
      return Math.PI * s.radius ** 2;
    case "rect":
      return s.width * s.height;
    case "square":
      return s.side ** 2;
  }
}

const shapes: Shape[] = [
  { kind: "circle", radius: 1 },
  { kind: "rect", width: 2, height: 3 },
  { kind: "square", side: 4 },
];
console.log(shapes.map((s) => area(s).toFixed(2)).join(", "));
```

```output
3.14, 6.00, 16.00
```

![The kind tag decides which shape a value is](images/discriminated.svg)

This pattern models states, events and messages cleanly, and the next chapter shows how TypeScript checks that every case is handled.

```quiz
? What does the type `"up" | "down"` accept?
* Only the strings "up" and "down"
- Any string
- Booleans

? What does `as const` do to an array literal?
* Infers literal types and makes it read-only
- Converts it to an object
- Removes its types

? In a discriminated union, what is the discriminant?
- The first property
* A common property whose literal value differs per member
- The name of the type
```

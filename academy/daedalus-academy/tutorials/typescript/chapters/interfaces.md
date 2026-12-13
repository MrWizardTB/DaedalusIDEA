# Interfaces and Type Aliases

Both `interface` and `type` name a shape so you can reuse it.

```typescript run
interface User {
  id: number;
  name: string;
  email?: string;
  readonly createdAt: Date;
}

type Point = { x: number; y: number };

const u: User = { id: 1, name: "Ada", createdAt: new Date(0) };
const p: Point = { x: 3, y: 4 };
console.log(u.name, u.createdAt.getUTCFullYear(), Math.hypot(p.x, p.y));
```

```output
Ada 1970 5
```

## Extending

Interfaces extend other interfaces; type aliases combine with `&` (an *intersection*: all properties of both):

```typescript run
interface Animal {
  name: string;
}
interface Pet extends Animal {
  owner: string;
}

type Timestamped = { createdAt: number };
type Post = { title: string } & Timestamped;

const rex: Pet = { name: "Rex", owner: "Ada" };
const post: Post = { title: "Hello", createdAt: 1700000000 };
console.log(`${rex.name} belongs to ${rex.owner}; "${post.title}" at ${post.createdAt}`);
```

```output
Rex belongs to Ada; "Hello" at 1700000000
```

## Methods and call signatures

```typescript run
interface Counter {
  count: number;
  increment(by?: number): void;
  reset(): void;
}

const counter: Counter = {
  count: 0,
  increment(by = 1) { this.count += by; },
  reset() { this.count = 0; },
};

counter.increment();
counter.increment(5);
console.log(counter.count);
```

```output
6
```

## interface or type?

| | `interface` | `type` |
|---|---|---|
| object shapes | yes | yes |
| unions, tuples, primitives | no | yes: `type Id = number \| string` |
| extend | `extends` | `&` |
| reopen to add members | yes (declaration merging) | no |

A common convention: `interface` for object shapes (especially public APIs and classes), `type` for unions and everything else. Either works for most cases; be consistent.

## Implementing an interface

A class can promise to fit an interface with `implements`; the compiler checks it:

```typescript run
interface Shape {
  area(): number;
  readonly name: string;
}

class Circle implements Shape {
  readonly name = "circle";
  radius: number;
  constructor(radius: number) {
    this.radius = radius;
  }
  area(): number {
    return Math.PI * this.radius ** 2;
  }
}

const shapes: Shape[] = [new Circle(1), { name: "unit square", area: () => 1 }];
for (const s of shapes) console.log(`${s.name}: ${s.area().toFixed(2)}`);
```

```output
circle: 3.14
unit square: 1.00
```

The plain object `{ name, area }` fits `Shape` too: structural typing does not care whether a value came from a class.

```quiz
? Which can a type alias describe that an interface cannot?
* A union such as number | string
- An object with methods
- Optional properties

? What does `A & B` mean?
- A or B
* A value with all the properties of A and of B
- A without B

? Does a plain object literal fit an interface that a class implements?
* Yes, if it has the right shape
- No, only instances of the class
- Only with a cast
```

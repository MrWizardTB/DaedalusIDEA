# Narrowing

**Narrowing** is how TypeScript follows your checks: after `if (typeof x === "string")`, it knows `x` is a string inside that branch.

```typescript run
function show(value: string | number | boolean | null): string {
  if (value === null) return "nothing";
  if (typeof value === "string") return `"${value.trim()}"`;    // string here
  if (typeof value === "number") return value.toFixed(2);       // number here
  return value ? "yes" : "no";                                  // boolean here
}

console.log([show(" hi "), show(3.14159), show(false), show(null)].join(" | "));
```

```output
"hi" | 3.14 | no | nothing
```

![Each check removes possibilities from the type](images/narrowing.svg)

## Other narrowing checks

| Check | Narrows to |
|---|---|
| `typeof x === "string"` | primitive types |
| `x instanceof Date` | a class |
| `"swim" in animal` | members that have that property |
| `Array.isArray(x)` | arrays |
| `x === "admin"` | a literal type |
| `if (x)` | removes `null`, `undefined` (and other falsy values) |

```typescript run
class Dog { bark() { return "woof"; } }
class Cat { meow() { return "meow"; } }

function speak(pet: Dog | Cat): string {
  return pet instanceof Dog ? pet.bark() : pet.meow();
}

type Fish = { swim: () => string };
type Bird = { fly: () => string };

function travel(a: Fish | Bird): string {
  return "swim" in a ? a.swim() : a.fly();
}

console.log(speak(new Dog()), speak(new Cat()));
console.log(travel({ swim: () => "splash" }), travel({ fly: () => "flap" }));
```

```output
woof meow
splash flap
```

## Optional chaining and nullish coalescing

```typescript run
interface User {
  name: string;
  address?: { city?: string };
}

const users: User[] = [{ name: "Ada", address: { city: "London" } }, { name: "Alan" }];
for (const u of users) {
  const city = u.address?.city ?? "unknown";   // ?. stops at undefined; ?? supplies a default
  console.log(`${u.name}: ${city}`);
}
```

```output
Ada: London
Alan: unknown
```

## Type predicates

A function returning `value is Type` teaches TypeScript a custom check:

```typescript run
interface Product { name: string; price: number }

function isProduct(x: unknown): x is Product {
  return typeof x === "object" && x !== null &&
    typeof (x as Product).name === "string" && typeof (x as Product).price === "number";
}

const data: unknown[] = [{ name: "tea", price: 2.5 }, { name: "broken" }, 42];
const products = data.filter(isProduct);   // Product[]
console.log(products.map((p) => `${p.name} ${p.price}`));
```

```output
[ 'tea 2.5' ]
```

## Exhaustiveness checking

Assign the leftover value to `never` in the `default` branch. If someone later adds a new case to the union and forgets to handle it, the code stops compiling:

```typescript run
type Status = "draft" | "published" | "archived";

function label(s: Status): string {
  switch (s) {
    case "draft": return "work in progress";
    case "published": return "live";
    case "archived": return "hidden";
    default: {
      const unreachable: never = s;   // error here if a case is missing
      return unreachable;
    }
  }
}

console.log(label("published"));
```

```output
live
```

```quiz
? Inside `if (typeof x === "number") { … }`, what type does x have?
* number
- unknown
- The original union

? What does `user.address?.city` give when address is undefined?
- An error
* undefined
- null

? What is a type predicate?
* A function whose return type `x is T` tells TypeScript what a true result means
- A comment that describes a type
- A special kind of class
```

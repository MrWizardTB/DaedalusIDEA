# Utility Types

TypeScript ships with generic types that transform other types. They save you from writing near-duplicate interfaces.

```typescript run
interface User {
  id: number;
  name: string;
  email: string;
  admin: boolean;
}

type UserPatch = Partial<User>;                 // every property optional
type PublicUser = Omit<User, "email" | "admin">;
type Credentials = Pick<User, "email">;
type FrozenUser = Readonly<User>;

function update(user: User, patch: UserPatch): User {
  return { ...user, ...patch };
}

const ada: User = { id: 1, name: "Ada", email: "ada@example.com", admin: false };
const promoted = update(ada, { admin: true });
const card: PublicUser = { id: promoted.id, name: promoted.name };
const login: Credentials = { email: ada.email };
const frozen: FrozenUser = ada;
console.log(promoted.admin, card, login, frozen.name);
```

```output
true { id: 1, name: 'Ada' } { email: 'ada@example.com' } Ada
```

![Pick, Omit and Partial build new types from User](images/utility.svg)

## The common ones

| Utility | Gives |
|---|---|
| `Partial<T>` | all properties optional |
| `Required<T>` | all properties required |
| `Readonly<T>` | all properties read-only |
| `Pick<T, K>` | only the properties `K` |
| `Omit<T, K>` | all properties except `K` |
| `Record<K, V>` | an object with keys `K` and values `V` |
| `Exclude<U, X>` | union `U` without the members in `X` |
| `Extract<U, X>` | the members of `U` that are in `X` |
| `NonNullable<T>` | `T` without `null` and `undefined` |
| `ReturnType<F>` | what function type `F` returns |
| `Parameters<F>` | `F`'s parameter types as a tuple |
| `Awaited<T>` | the value a promise resolves to |

## Unions and functions

```typescript run
type Event = "click" | "scroll" | "keydown" | "resize";
type UserEvent = Exclude<Event, "resize" | "scroll">;   // "click" | "keydown"

function makeOrder(item: string, qty: number) {
  return { item, qty, total: qty * 2.5 };
}
type Order = ReturnType<typeof makeOrder>;              // { item: string; qty: number; total: number }
type OrderArgs = Parameters<typeof makeOrder>;          // [item: string, qty: number]

const handled: UserEvent[] = ["click", "keydown"];
const args: OrderArgs = ["tea", 4];
const order: Order = makeOrder(...args);
console.log(handled, order);
```

```output
[ 'click', 'keydown' ] { item: 'tea', qty: 4, total: 10 }
```

`ReturnType<typeof makeOrder>` derives a type from existing code, so the two can never drift apart.

## satisfies

`satisfies` checks that a value fits a type **without** widening the value's own inferred type:

```typescript run
type Theme = Record<string, string | [number, number, number]>;

const palette = {
  gold: "#e8b04b",
  night: [11, 17, 32],
} satisfies Theme;

console.log(palette.gold.toUpperCase());   // still known to be a string
console.log(palette.night[0] + 1);         // still known to be a tuple
```

```output
#E8B04B
12
```

```quiz
? What does Partial<User> make?
* A type where every User property is optional
- A type with half the properties
- A read-only User

? Which gives User without its email property?
- Pick<User, "email">
* Omit<User, "email">
- Exclude<User, "email">

? What does `satisfies` do that a type annotation does not?
* Checks the value against a type while keeping its narrower inferred type
- Converts the value at run time
- Makes the value optional
```

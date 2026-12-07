# Variables: let and const

Variables are named containers for values. Modern JavaScript declares them with `const` or `let`.

```javascript run
const name = "Ada";
let score = 10;
score = score + 5;
console.log(name, score);
```

```output
Ada 15
```

- **`const`** cannot be reassigned. Use it by default.
- **`let`** can be reassigned. Use it when the value really changes, like a counter.

Reassigning a `const` is an error:

```javascript run
const limit = 3;
try {
  limit = 4;
} catch (e) {
  console.log(e.name + ": " + e.message);
}
```

```output
TypeError: Assignment to constant variable.
```

## const does not freeze objects

`const` fixes the *variable*, not the value it points to. An object or array declared with `const` can still change:

```javascript run
const list = [1, 2];
list.push(3);
console.log(list);
```

```output
[ 1, 2, 3 ]
```

## Block scope

`let` and `const` exist only inside the block `{ }` where they are declared:

```javascript run
let x = "outer";
{
  let x = "inner";
  console.log(x);
}
console.log(x);
```

```output
inner
outer
```

## Naming

- Names may contain letters, digits, `_` and `$`, and must not start with a digit.
- They are case-sensitive: `total` and `Total` differ.
- The convention is **camelCase**: `userName`, `totalPrice`.
- Constants that never change across the program are often written `MAX_SIZE`.

## var, the old way

Old code uses `var`. It is *function*-scoped instead of block-scoped, and it can be used before its declaration line (as `undefined`). Prefer `let` and `const`:

```javascript run
console.log(early);
var early = "set later";
for (var i = 0; i < 3; i++) {}
console.log(i);
```

```output
undefined
3
```

With `let`, both lines would be errors, which is the safer behaviour.

```quiz
? Which keyword should you use by default?
* const
- let
- var

? Can you push to an array declared with `const`?
* Yes, const only stops the variable from being reassigned
- No, const freezes the array

? Which naming style is conventional for JavaScript variables?
- snake_case
* camelCase
- PascalCase
```

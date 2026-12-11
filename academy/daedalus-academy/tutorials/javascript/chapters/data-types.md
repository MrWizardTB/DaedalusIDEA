# Data Types

JavaScript has seven *primitive* types and one structural type, **object**. The `typeof` operator tells them apart.

```javascript run
console.log(typeof 42);
console.log(typeof 3.14);
console.log(typeof "text");
console.log(typeof true);
console.log(typeof undefined);
console.log(typeof null);
console.log(typeof 10n);
console.log(typeof Symbol("id"));
console.log(typeof { a: 1 });
console.log(typeof [1, 2]);
console.log(typeof function () {});
```

```output
number
number
string
boolean
undefined
object
bigint
symbol
object
object
function
```

| Type | Examples | Notes |
|---|---|---|
| `number` | `42`, `3.14`, `NaN`, `Infinity` | One type for integers and decimals |
| `bigint` | `10n` | Whole numbers of any size |
| `string` | `"hi"`, `'hi'`, `` `hi` `` | Text |
| `boolean` | `true`, `false` | |
| `undefined` | `undefined` | A variable that has no value yet |
| `null` | `null` | "Intentionally empty" (`typeof null` is `"object"`, a historic bug) |
| `symbol` | `Symbol("id")` | Unique keys |
| `object` | `{}`, `[]`, functions, dates | Everything else |

Use `Array.isArray(x)` to recognise arrays, since `typeof` says `"object"`.

## Numbers

All numbers are 64-bit floating point, so very large integers lose precision and some decimals are inexact:

```javascript run
console.log(0.1 + 0.2);
console.log((0.1 + 0.2).toFixed(2));
console.log(7 / 2, Math.floor(7 / 2), 7 % 2);
console.log(Number.MAX_SAFE_INTEGER);
console.log(2n ** 64n);
console.log(1 / 0, -1 / 0, 0 / 0);
```

```output
0.30000000000000004
0.30
3.5 3 1
9007199254740991
18446744073709551616n
Infinity -Infinity NaN
```

`NaN` ("not a number") is the result of an invalid calculation. Test for it with `Number.isNaN(x)`, because `NaN === NaN` is `false`.

## Converting between types

```javascript run
console.log(Number("42") + 1);
console.log(parseInt("42px"), parseFloat("3.5kg"));
console.log(Number("abc"));
console.log(String(99) + " bottles");
console.log(Boolean(0), Boolean("0"), Boolean(""), Boolean([]));
```

```output
43
42 3.5
NaN
99 bottles
false true false true
```

## Truthy and falsy

In a condition, these values count as **false**: `false`, `0`, `-0`, `0n`, `""`, `null`, `undefined` and `NaN`. Everything else, including `"0"`, `[]` and `{}`, is **true**.

## null and undefined

```javascript run
let notSet;
const empty = null;
console.log(notSet, empty);
console.log(notSet ?? "default", empty ?? "default", 0 ?? "default");
```

```output
undefined null
default default 0
```

The `??` operator gives a fallback only for `null` and `undefined`, unlike `||`, which also replaces `0` and `""`.

```quiz
? What does `typeof null` return?
- "null"
* "object"
- "undefined"

? What is `0.1 + 0.2 === 0.3`?
- true
* false
> Floating point cannot represent these decimals exactly.

? Which value is truthy?
- 0
- ""
* "0"
```

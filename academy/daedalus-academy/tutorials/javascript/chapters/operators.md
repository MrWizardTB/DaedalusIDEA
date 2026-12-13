# Operators and Comparison

## Arithmetic

| Operator | Meaning | Example | Result |
|---|---|---|---|
| `+` | Add (or join strings) | `5 + 2` | `7` |
| `-` | Subtract | `5 - 2` | `3` |
| `*` | Multiply | `5 * 2` | `10` |
| `/` | Divide | `5 / 2` | `2.5` |
| `%` | Remainder | `5 % 2` | `1` |
| `**` | Power | `5 ** 2` | `25` |
| `++`, `--` | Add or subtract one | `i++` | |

```javascript run
let n = 10;
n += 5;
n *= 2;
n--;
console.log(n);
console.log(2 ** 10, 17 % 5);
```

```output
29
1024 2
```

## + with strings

If either side of `+` is a string, `+` joins strings. The other operators convert to numbers:

```javascript run
console.log(1 + 2);
console.log("1" + 2);
console.log(1 + 2 + "3");
console.log("6" * "7");
console.log("5" - 2);
```

```output
3
12
33
42
3
```

## === versus ==

Always compare with `===` (strict equality) and `!==`. The loose `==` converts types first, with confusing results:

```javascript run
console.log(1 === 1, 1 === "1");
console.log(1 == "1", 0 == "", null == undefined);
console.log(NaN === NaN, Number.isNaN(NaN));
console.log([1] === [1]);
```

```output
true false
true true true
false true
false
```

Two objects or arrays are equal only if they are **the same** object, not if they look alike.

## Comparison and logic

```javascript run
const age = 20;
const member = false;
console.log(age >= 18 && member);
console.log(age >= 18 || member);
console.log(!member);
console.log("apple" < "banana");
```

```output
false
true
true
true
```

`&&` and `||` *short-circuit* and return one of their operands:

```javascript run
const user = { name: "" };
console.log(user.name || "anonymous");
console.log(user.name ?? "anonymous");
console.log(user.address?.city);
console.log(user.address?.city ?? "unknown city");
```

```output
anonymous

undefined
unknown city
```

- `a || b`: `b` if `a` is falsy.
- `a ?? b`: `b` only if `a` is `null` or `undefined`.
- `a?.b`: *optional chaining*, gives `undefined` instead of an error when `a` is missing.

## The conditional operator

```javascript run
const score = 72;
console.log(score >= 50 ? "pass" : "fail");
```

```output
pass
```

```quiz
? What is `"2" + 2`?
- 4
* "22"
- an error

? Which comparison should you use?
* ===
- ==
- =

? What does `user?.address` do when `user` is undefined?
* Returns undefined instead of throwing an error
- Throws a TypeError
- Returns null
```

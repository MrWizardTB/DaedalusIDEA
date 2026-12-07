# Loops

## for

The classic `for` loop has three parts: start, condition, and step.

```javascript run
for (let i = 1; i <= 3; i++) {
  console.log("round", i);
}
```

```output
round 1
round 2
round 3
```

## for...of: the values of an iterable

`for...of` loops over arrays, strings, maps, sets and more. It is the loop to use most of the time.

```javascript run
const colors = ["red", "green", "blue"];
for (const color of colors) {
  console.log(color);
}
for (const [index, color] of colors.entries()) {
  console.log(index, color);
}
```

```output
red
green
blue
0 red
1 green
2 blue
```

## for...in: the keys of an object

```javascript run
const scores = { ada: 9, alan: 7 };
for (const name in scores) {
  console.log(name, scores[name]);
}
for (const [name, score] of Object.entries(scores)) {
  console.log(`${name}: ${score}`);
}
```

```output
ada 9
alan 7
ada: 9
alan: 7
```

Do not use `for...in` on arrays; it loops over keys as strings, and may include inherited properties.

## while and do...while

```javascript run
let n = 5;
while (n > 0) {
  n -= 2;
}
console.log(n);

let tries = 0;
do {
  tries++;
} while (tries < 3);
console.log(tries);
```

```output
-1
3
```

A `do...while` body always runs at least once.

## break and continue

```javascript run
for (let i = 1; i <= 10; i++) {
  if (i % 2 === 0) continue;
  if (i > 7) break;
  console.log(i);
}
```

```output
1
3
5
7
```

## Array methods instead of loops

Many loops are clearer as array methods, which the *Arrays* chapter covers:

```javascript run
const prices = [5, 12, 8, 20];
prices.forEach((p, i) => console.log(`#${i}: ${p}`));
console.log(prices.filter((p) => p > 10));
```

```output
#0: 5
#1: 12
#2: 8
#3: 20
[ 12, 20 ]
```

```quiz
? Which loop goes over the values of an array?
* for...of
- for...in
- for each in

? How often does a `do...while` body run when the condition is false from the start?
- Never
* Once

? What does `continue` do?
* Skips to the next round of the loop
- Ends the loop
- Restarts the loop
```

# Arrays

An array is an ordered list of values, written in square brackets.

```javascript run
const fruits = ["apple", "banana", "cherry"];
console.log(fruits.length);
console.log(fruits[0], fruits.at(-1));
fruits[1] = "blueberry";
console.log(fruits);
```

```output
3
apple cherry
[ 'apple', 'blueberry', 'cherry' ]
```

## Adding and removing

| Method | Does | Returns |
|---|---|---|
| `push(x)` | Adds at the end | The new length |
| `pop()` | Removes the last item | That item |
| `unshift(x)` | Adds at the start | The new length |
| `shift()` | Removes the first item | That item |
| `splice(i, n, ...items)` | Removes `n` items at `i`, inserts `items` | The removed items |

```javascript run
const stack = [1, 2];
stack.push(3);
console.log(stack.pop(), stack);
stack.unshift(0);
console.log(stack);
const letters = ["a", "b", "c", "d"];
letters.splice(1, 2, "X");
console.log(letters);
```

```output
3 [ 1, 2 ]
[ 0, 1, 2 ]
[ 'a', 'X', 'd' ]
```

## Searching

```javascript run
const nums = [4, 8, 15, 16, 23, 42];
console.log(nums.includes(15), nums.indexOf(16));
console.log(nums.find((n) => n > 10), nums.findIndex((n) => n > 10));
console.log(nums.some((n) => n > 40), nums.every((n) => n > 0));
```

```output
true 3
15 2
true true
```

## map, filter, reduce

These three methods return new values and leave the array unchanged:

```javascript run
const prices = [10, 25, 7, 40];

const withTax = prices.map((p) => p * 1.2);
const expensive = prices.filter((p) => p >= 20);
const total = prices.reduce((sum, p) => sum + p, 0);

console.log(withTax);
console.log(expensive);
console.log(total);
```

```output
[ 12, 30, 8.4, 48 ]
[ 25, 40 ]
82
```

## Sorting

`sort()` changes the array in place and, without a compare function, sorts **as strings**:

```javascript run
console.log([10, 9, 1, 100].sort());
console.log([10, 9, 1, 100].sort((a, b) => a - b));
const people = [{ name: "Bo", age: 30 }, { name: "Al", age: 25 }];
console.log(people.toSorted((a, b) => a.age - b.age).map((p) => p.name));
```

```output
[ 1, 10, 100, 9 ]
[ 1, 9, 10, 100 ]
[ 'Al', 'Bo' ]
```

`toSorted()` (and `toReversed()`) return a sorted copy instead of changing the original.

## Other useful methods

```javascript run
console.log([1, [2, [3]]].flat(Infinity));
console.log([1, 2, 3].join(" + "));
console.log([..."abc"].reverse());
console.log(Array.from({ length: 4 }, (_, i) => i * i));
console.log([1, 2, 3, 4, 5].slice(1, 3));
```

```output
[ 1, 2, 3 ]
1 + 2 + 3
[ 'c', 'b', 'a' ]
[ 0, 1, 4, 9 ]
[ 2, 3 ]
```

```quiz
? What does `[3, 1, 2].map(x => x * 2)` return?
* [ 6, 2, 4 ]
- [ 2, 4, 6 ]
- 12

? Why does `[10, 9, 1].sort()` give `[ 1, 10, 9 ]`?
* Without a compare function, sort compares items as strings
- sort is broken
- 10 is smaller than 9 in JavaScript

? Which method combines all items into one value?
- map
- filter
* reduce
```

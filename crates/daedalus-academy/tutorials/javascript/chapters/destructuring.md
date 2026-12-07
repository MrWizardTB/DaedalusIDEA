# Destructuring and Spread

*Destructuring* unpacks values from arrays and objects into variables. The *spread* and *rest* syntax `...` expands or collects them.

## Array destructuring

```javascript run
const [first, second, ...others] = [10, 20, 30, 40];
console.log(first, second, others);

let x = 1;
let y = 2;
[x, y] = [y, x];
console.log(x, y);

const [, , third = "none"] = ["a", "b"];
console.log(third);
```

```output
10 20 [ 30, 40 ]
2 1
none
```

## Object destructuring

```javascript run
const user = { id: 7, name: "Ada", role: "admin", city: "London" };

const { name, role } = user;
console.log(name, role);

const { id: userId, email = "no email", ...rest } = user;
console.log(userId, email, rest);
```

```output
Ada admin
7 no email { name: 'Ada', role: 'admin', city: 'London' }
```

`id: userId` renames, `= "no email"` gives a default, and `...rest` collects the remaining properties.

## In function parameters

Destructuring parameters makes options objects readable:

```javascript run
function createButton({ label, color = "gray", size = "medium" }) {
  return `${size} ${color} button: ${label}`;
}

console.log(createButton({ label: "Save", color: "green" }));

const points = [[1, 2], [3, 4]];
for (const [px, py] of points) {
  console.log(px + py);
}
```

```output
medium green button: Save
3
7
```

## Spread

`...` spreads the items of an array, or the properties of an object, into a new one:

```javascript run
const a = [1, 2];
const b = [3, 4];
console.log([...a, ...b, 5]);
console.log(Math.max(...b));

const defaults = { theme: "light", fontSize: 14 };
const settings = { ...defaults, fontSize: 16 };
console.log(settings);
```

```output
[ 1, 2, 3, 4, 5 ]
4
{ theme: 'light', fontSize: 16 }
```

Later properties override earlier ones, which makes "defaults plus overrides" a one-liner.

## Updating without changing the original

```javascript run
const todo = { id: 1, text: "write tests", done: false };
const finished = { ...todo, done: true };
const list = [todo];
const longer = [...list, { id: 2, text: "ship", done: false }];
console.log(todo.done, finished.done, list.length, longer.length);
```

```output
false true 1 2
```

```quiz
? What is `rest` after `const [a, ...rest] = [1, 2, 3]`?
- 2
* [ 2, 3 ]
- [ 1, 2, 3 ]

? What does `{ ...defaults, size: 2 }` do?
* Copies defaults and then sets size to 2
- Changes defaults in place
- Creates an array

? How do you give a destructured property a default value?
* const { color = "red" } = options;
- const { color: "red" } = options;
- const { color ?? "red" } = options;
```

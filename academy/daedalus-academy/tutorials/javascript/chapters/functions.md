# Functions and Arrow Functions

Functions package code to run on demand.

## Declarations

```javascript run
function greet(name) {
  return `Hello, ${name}!`;
}
console.log(greet("Ada"));
console.log(greet());
```

```output
Hello, Ada!
Hello, undefined!
```

A missing argument is `undefined`; a function without `return` returns `undefined`.

## Default and rest parameters

```javascript run
function power(base, exponent = 2) {
  return base ** exponent;
}

function sum(...numbers) {
  return numbers.reduce((total, n) => total + n, 0);
}

console.log(power(5), power(2, 8));
console.log(sum(1, 2, 3, 4));
```

```output
25 256
10
```

## Arrow functions

Arrow functions are a short syntax, ideal for small callbacks. With a single expression, the value is returned automatically:

```javascript run
const square = (x) => x * x;
const add = (a, b) => a + b;
const shout = (s) => {
  const loud = s.toUpperCase();
  return loud + "!";
};
const makeUser = (name) => ({ name, active: true });

console.log(square(9), add(2, 3), shout("hey"));
console.log(makeUser("Linus"));
```

```output
81 5 HEY!
{ name: 'Linus', active: true }
```

To return an object from a one-line arrow function, wrap it in parentheses.

## Functions are values

Functions can be stored in variables, passed to other functions and returned from them:

```javascript run
function applyTwice(fn, value) {
  return fn(fn(value));
}

function multiplier(factor) {
  return (n) => n * factor;
}

const triple = multiplier(3);
console.log(applyTwice(triple, 2));
console.log([1, 2, 3].map(multiplier(10)));
```

```output
18
[ 10, 20, 30 ]
```

## Closures

A function remembers the variables of the place where it was created, even after that place has finished running. This is a *closure*:

```javascript run
function makeCounter() {
  let count = 0;
  return () => {
    count++;
    return count;
  };
}

const next = makeCounter();
next();
next();
console.log(next());
const other = makeCounter();
console.log(other());
```

```output
3
1
```

Each counter keeps its own private `count`.

## Hoisting

Function *declarations* can be called before they appear in the code; function *expressions* and arrow functions cannot:

```javascript run
console.log(early(2));
function early(x) {
  return x * 10;
}
```

```output
20
```

```quiz
? What does a function without `return` give back?
- null
* undefined
- 0

? How do you return an object literal from an arrow function in one line?
* Wrap it in parentheses: () => ({ a: 1 })
- () => { a: 1 }
- () => return { a: 1 }

? What is a closure?
* A function that remembers variables from where it was created
- A function that closes the program
- A function with no parameters
```

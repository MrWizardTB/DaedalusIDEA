# JavaScript Overview

**JavaScript** is the programming language of the web. Every modern browser runs it, so it can make pages interactive: respond to clicks, validate forms, fetch data, draw games. With **Node.js** it also runs outside the browser, for servers, tools and scripts.

Despite the name, JavaScript is unrelated to Java. It was created in 1995 by Brendan Eich in ten days, and is standardised as **ECMAScript**; a new edition is published every year.

## Your first program

```javascript run
console.log("Hello, JavaScript!");
```

```output
Hello, JavaScript!
```

`console.log` prints a value. In a browser it goes to the developer tools' console (F12); in Node.js and in Daedalus Academy it goes to the Run console.

## A taste of the language

```javascript run
const languages = ["JavaScript", "Python", "Rust"];

for (const [i, name] of languages.entries()) {
  console.log(`${i + 1}. ${name} has ${name.length} letters`);
}

const total = languages.reduce((sum, name) => sum + name.length, 0);
console.log(`${total} letters in all`);
```

```output
1. JavaScript has 10 letters
2. Python has 6 letters
3. Rust has 4 letters
20 letters in all
```

## What JavaScript is like

- **Dynamically typed**: variables can hold any kind of value.
- **Multi-paradigm**: you can write with functions, objects or classes.
- **Event-driven and asynchronous**: code reacts to clicks, timers and network replies without blocking.
- **Everywhere**: browsers, servers (Node.js, Deno, Bun), phones, desktop apps.

> Examples in this tutorial run with Node.js. The chapter on the DOM uses the browser instead, because the DOM only exists in web pages.

```quiz
? Where does JavaScript run?
- Only in browsers
* In browsers and, with runtimes like Node.js, outside them
- Only on servers

? What is the official standard of JavaScript called?
- JavaScript Standard
* ECMAScript
- Java

? What does `console.log("hi")` do?
* Prints hi to the console
- Shows a pop-up
- Writes hi into the page
```

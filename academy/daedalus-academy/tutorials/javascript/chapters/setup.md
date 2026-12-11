# Running JavaScript

There are two common places to run JavaScript: a web browser and Node.js.

## In the browser

Every browser has a JavaScript console in its developer tools (press F12, then open *Console*). Type an expression and press Enter:

```text
> 2 + 3
5
> "web".toUpperCase()
'WEB'
```

In a web page, scripts are added with the `<script>` element:

```html run
<p id="out">...</p>
<script>
  document.getElementById("out").textContent = "Written by JavaScript at " + new Date().toLocaleTimeString();
</script>
```

## With Node.js

Install Node.js from nodejs.org (the LTS version), then check it in a terminal:

```bash
node --version
```

Run a file with `node`:

```bash
node main.js
```

Typing `node` alone opens an interactive prompt, like the browser console.

> In Daedalus Academy, **Try it** runs JavaScript examples with the `node` installed on your computer. If it is missing, the Run console offers to install it.

## Statements and semicolons

JavaScript runs statements from top to bottom. Semicolons end statements; they are optional in most places, but this tutorial always writes them, which avoids a few surprises.

```javascript run
console.log("one");
console.log("two");
// A comment on one line.
/* A comment
   over several lines. */
console.log("three");
```

```output
one
two
three
```

## Strict mode and modern JavaScript

All examples here use modern JavaScript (ES2015 and later): `let` and `const`, arrow functions, classes and modules. Older code you find online may use `var` and other patterns explained along the way.

```quiz
? How do you open the browser's JavaScript console?
* Press F12 and choose Console
- Right-click and choose Print
- Type javascript: in the address bar

? Which command runs `app.js` with Node.js?
- run app.js
* node app.js
- js app.js

? Which element adds JavaScript to a web page?
- <js>
* <script>
- <code>
```

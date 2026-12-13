# TypeScript Overview

TypeScript is JavaScript with **types**. You write ordinary JavaScript, add type annotations where they help, and the TypeScript compiler checks the whole program before it runs. It was released by Microsoft in 2012 and is now the default choice for large JavaScript projects: VS Code, Angular, Slack and countless web apps are written in it.

![tsc checks the types, then emits plain JavaScript](images/compile.svg)

## Errors before you run

In JavaScript, a typo in a property name or a missing argument is found when that line runs, often by a user. TypeScript finds it in the editor:

```ts
function total(price: number, qty: number): number {
  return price * qty;
}

total(9.99);          // error: Expected 2 arguments, but got 1
total("9.99", 3);     // error: Argument of type 'string' is not assignable to 'number'
```

Code that type-checks runs exactly like the JavaScript it becomes:

```typescript run
function total(price: number, qty: number): number {
  return price * qty;
}

const items: string[] = ["tea", "jam"];
console.log(`${items.length} items, ${total(2.5, 4)} total`);
```

```output
2 items, 10 total
```

## Types disappear at run time

Types exist only for the checker. The emitted JavaScript has none of them, so TypeScript adds no run-time cost and no run-time checks: data from outside (JSON, user input) still needs validating.

## Running TypeScript

- `tsc` (the compiler, `npm install -D typescript`) type-checks and writes `.js` files.
- **Node.js 23.6+** can run `.ts` files directly by stripping the types, without checking them. That is what **Try it** uses, so the examples here avoid the few TypeScript features that need real compilation (`enum`, `namespace` and constructor parameter properties).
- In a project, run `tsc --noEmit` (or let your editor do it) to see type errors.

```quiz
? When does TypeScript find type errors?
* Before the program runs, when the code is checked
- Only when the faulty line runs
- Never; types are just comments

? What happens to type annotations in the emitted JavaScript?
- They become run-time checks
* They are removed
- They are kept as comments

? Does TypeScript validate JSON that arrives at run time?
- Yes, automatically
* No, run-time data still needs validating
- Only for numbers
```

# Typed Functions

Annotate each parameter; the return type is inferred, but writing it documents the function and catches mistakes inside it.

```typescript run
function area(width: number, height: number = 1): number {
  return width * height;
}

function greet(name: string, title?: string): string {   // optional parameter
  return title ? `Hello, ${title} ${name}` : `Hello, ${name}`;
}

const double = (n: number): number => n * 2;

console.log(area(3, 4), area(5), greet("Ada"), greet("Hopper", "Admiral"), double(21));
```

```output
12 5 Hello, Ada Hello, Admiral Hopper 42
```

## Rest parameters

```typescript run
function sum(...values: number[]): number {
  return values.reduce((a, b) => a + b, 0);
}

console.log(sum(), sum(1, 2, 3));
const prices = [10, 20, 30];
console.log(sum(...prices));
```

```output
0 6
60
```

## Function types

A function can be described by a type, which is how callbacks get checked:

```typescript run
type Transform = (value: number) => number;

function applyAll(values: number[], f: Transform): number[] {
  return values.map(f);
}

const square: Transform = (n) => n * n;   // n is inferred as number
console.log(applyAll([1, 2, 3], square));
console.log(applyAll([1, 2, 3], (n) => n + 0.5));
```

```output
[ 1, 4, 9 ]
[ 1.5, 2.5, 3.5 ]
```

Because `Transform` says what `n` is, the arrow functions need no annotations: TypeScript infers them from context.

## Overloads

When a function's return type depends on its argument types, declare several *overload signatures* before the implementation:

```typescript run
function parse(input: string): number;
function parse(input: string[]): number[];
function parse(input: string | string[]): number | number[] {
  return Array.isArray(input) ? input.map(Number) : Number(input);
}

const one = parse("42");          // type: number
const many = parse(["1", "2"]);   // type: number[]
console.log(one + 1, many.length);
```

```output
43 2
```

## Object parameters

For more than two or three parameters, take one object. Destructure it with defaults:

```typescript run
interface ChartOptions {
  width?: number;
  height?: number;
  title: string;
}

function drawChart({ width = 640, height = 480, title }: ChartOptions): string {
  return `${title}: ${width}x${height}`;
}

console.log(drawChart({ title: "Sales" }));
console.log(drawChart({ title: "Visitors", height: 200 }));
```

```output
Sales: 640x480
Visitors: 640x200
```

```quiz
? What does `title?: string` in a parameter list mean?
* The parameter can be left out
- The parameter can be any type
- The parameter must be a string literal

? Why do the arrow functions passed to applyAll need no annotations?
* TypeScript infers the parameter types from the Transform type
- Arrow functions are not type-checked
- They are any

? When are overload signatures useful?
- To make a function faster
* When the return type depends on the argument types
- To allow any number of arguments
```

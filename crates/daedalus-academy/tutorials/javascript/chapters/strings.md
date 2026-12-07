# Strings and Template Literals

Strings hold text. They can be written with double quotes, single quotes or backticks.

```javascript run
const a = "double";
const b = 'single';
const c = `backtick`;
console.log(a, b, c);
console.log("It's fine", 'He said "hi"');
console.log("Line one\nLine two\tTabbed");
```

```output
double single backtick
It's fine He said "hi"
Line one
Line two	Tabbed
```

## Template literals

Backtick strings are *template literals*: they can span lines and embed expressions with `${...}`:

```javascript run
const item = "coffee";
const price = 3.5;
const qty = 2;
console.log(`${qty} × ${item} = $${(price * qty).toFixed(2)}`);

const card = `
Name: Ada
Role: ${"engineer".toUpperCase()}
`;
console.log(card.trim());
```

```output
2 × coffee = $7.00
Name: Ada
Role: ENGINEER
```

## Length and characters

```javascript run
const word = "JavaScript";
console.log(word.length);
console.log(word[0], word.at(-1));
console.log(word.slice(0, 4), word.slice(4));
console.log(word.indexOf("S"), word.includes("Script"));
```

```output
10
J t
Java Script
4 true
```

Strings are immutable: methods return new strings.

## Common methods

```javascript run
const s = "  Hello, World  ";
console.log(`[${s.trim()}]`);
console.log(s.trim().toLowerCase());
console.log(s.trim().replace("World", "JS"));
console.log("a-b-c".replaceAll("-", "+"));
console.log("a,b,c".split(","));
console.log(["2026", "12", "07"].join("-"));
console.log("7".padStart(3, "0"), "ab".repeat(3));
console.log("file.txt".endsWith(".txt"), "hello".startsWith("he"));
```

```output
[Hello, World]
hello, world
Hello, JS
a+b+c
[ 'a', 'b', 'c' ]
2026-12-07
007 ababab
true true
```

## Looping over characters

```javascript run
for (const ch of "hey") {
  console.log(ch);
}
console.log([..."olleh"].reverse().join(""));
```

```output
h
e
y
hello
```

## Comparing and sorting text

```javascript run
const names = ["émile", "Zoe", "adam"];
console.log([...names].sort());
console.log([...names].sort((x, y) => x.localeCompare(y)));
```

```output
[ 'Zoe', 'adam', 'émile' ]
[ 'adam', 'émile', 'Zoe' ]
```

Plain `sort()` compares character codes, so capitals come before lowercase and accented letters come last; `localeCompare` sorts the way people expect.

```quiz
? Which string type lets you embed `${expressions}`?
- "double quotes"
- 'single quotes'
* `backticks`

? What does `"abc".at(-1)` return?
* "c"
- "a"
- undefined

? Do string methods change the original string?
- Yes
* No, strings are immutable; methods return new strings
```

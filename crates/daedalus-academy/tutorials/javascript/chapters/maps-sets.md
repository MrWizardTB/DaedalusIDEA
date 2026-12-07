# Map, Set and JSON

## Map

A `Map` stores key → value pairs like an object, but keys can be **any** type, it remembers insertion order, and it knows its size:

```javascript run
const visits = new Map();
visits.set("home", 3);
visits.set("about", 1);
visits.set("home", visits.get("home") + 1);

console.log(visits.get("home"), visits.has("blog"), visits.size);
for (const [page, count] of visits) {
  console.log(page, count);
}
```

```output
4 false 2
home 4
about 1
```

Use a `Map` for data that changes often or has non-string keys; use a plain object for fixed records.

## Set

A `Set` holds unique values:

```javascript run
const tags = new Set(["js", "web", "js", "css"]);
console.log(tags.size, tags.has("web"));
tags.add("html");
tags.delete("css");
console.log([...tags]);

const unique = [...new Set([3, 1, 3, 2, 1])];
console.log(unique);
```

```output
3 true
[ 'js', 'web', 'html' ]
[ 3, 1, 2 ]
```

## Counting with a Map

```javascript run
const words = "the cat and the hat and the bat".split(" ");
const counts = new Map();
for (const w of words) {
  counts.set(w, (counts.get(w) ?? 0) + 1);
}
console.log(Object.fromEntries(counts));
```

```output
{ the: 3, cat: 1, and: 2, hat: 1, bat: 1 }
```

## JSON

JSON (JavaScript Object Notation) is the standard text format for exchanging data on the web. `JSON.stringify` turns a value into text; `JSON.parse` reads it back:

```javascript run
const data = { name: "Ada", langs: ["JS", "Rust"], active: true, manager: null };
const text = JSON.stringify(data);
console.log(text);

const back = JSON.parse(text);
console.log(back.langs[1]);

console.log(JSON.stringify({ a: 1, b: [1, 2] }, null, 2));
```

```output
{"name":"Ada","langs":["JS","Rust"],"active":true,"manager":null}
Rust
{
  "a": 1,
  "b": [
    1,
    2
  ]
}
```

JSON is stricter than JavaScript: keys need double quotes, and functions, `undefined` and comments are not allowed.

```javascript run
try {
  JSON.parse("{name: 'Ada'}");
} catch (e) {
  console.log("invalid JSON:", e.name);
}
```

```output
invalid JSON: SyntaxError
```

```quiz
? What can be a key in a Map but not (directly) in a plain object?
* An object or a number, kept as itself
- A string
- Nothing; they are the same

? What does `[...new Set([1, 1, 2])]` produce?
* [ 1, 2 ]
- [ 1, 1, 2 ]
- 2

? Which function turns a JavaScript value into JSON text?
- JSON.parse
* JSON.stringify
- JSON.text
```

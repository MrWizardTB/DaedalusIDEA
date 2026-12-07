# Objects

An object stores *properties*: named values, written as `key: value` pairs in braces.

```javascript run
const book = {
  title: "Dune",
  author: "Frank Herbert",
  pages: 412,
  "release year": 1965,
};

console.log(book.title);
console.log(book["release year"]);
book.pages = 896;
book.read = true;
delete book.author;
console.log(book);
```

```output
Dune
1965
{ title: 'Dune', pages: 896, 'release year': 1965, read: true }
```

Use dot notation for normal names, and brackets for names with spaces or names held in a variable.

## Methods and this

A function stored in an object is a *method*. Inside it, `this` is the object the method was called on:

```javascript run
const account = {
  owner: "Ada",
  balance: 100,
  deposit(amount) {
    this.balance += amount;
    return this.balance;
  },
};

console.log(account.deposit(50));
```

```output
150
```

Arrow functions do not have their own `this`, so do not use them as methods.

## Shorthand and computed keys

```javascript run
const name = "Grace";
const born = 1906;
const field = "language";
const person = { name, born, [field]: "COBOL" };
console.log(person);
```

```output
{ name: 'Grace', born: 1906, language: 'COBOL' }
```

## Looping over an object

```javascript run
const stock = { apples: 4, pears: 0, plums: 7 };
console.log(Object.keys(stock));
console.log(Object.values(stock));
for (const [fruit, count] of Object.entries(stock)) {
  if (count > 0) console.log(`${fruit}: ${count}`);
}
console.log("pears" in stock, Object.hasOwn(stock, "kiwis"));
```

```output
[ 'apples', 'pears', 'plums' ]
[ 4, 0, 7 ]
apples: 4
plums: 7
true false
```

## Nested objects and optional chaining

```javascript run
const order = {
  id: 7,
  customer: { name: "Linus", address: { city: "Helsinki" } },
  items: [{ sku: "A1", qty: 2 }],
};

console.log(order.customer.address.city);
console.log(order.items[0].qty);
console.log(order.shipping?.date ?? "not shipped");
```

```output
Helsinki
2
not shipped
```

## Objects are references

Assigning an object copies the **reference**, not the object:

```javascript run
const a = { n: 1 };
const b = a;
b.n = 99;
console.log(a.n);

const copy = { ...a };
copy.n = 5;
console.log(a.n, copy.n);

const deep = structuredClone({ inner: { n: 1 } });
console.log(deep);
```

```output
99
99 5
{ inner: { n: 1 } }
```

`{ ...a }` makes a shallow copy; `structuredClone` copies nested objects too.

```quiz
? How do you read a property whose name is held in the variable `key`?
- obj.key
* obj[key]
- obj->key

? After `const b = a; b.x = 1;` where `a` is an object, does `a.x` equal 1?
* Yes, a and b refer to the same object
- No, b is a copy

? What does `Object.entries(obj)` return?
* An array of [key, value] pairs
- Only the keys
- A copy of the object
```

# Classes

TypeScript adds types and access modifiers to JavaScript classes.

```typescript run
class BankAccount {
  readonly owner: string;
  private balance = 0;          // TypeScript-only privacy, checked at compile time
  #pin: string;                 // JavaScript private field, private at run time too

  constructor(owner: string, pin: string) {
    this.owner = owner;
    this.#pin = pin;
  }

  deposit(amount: number): this {
    if (amount <= 0) throw new Error("amount must be positive");
    this.balance += amount;
    return this;
  }

  checkPin(pin: string): boolean {
    return pin === this.#pin;
  }

  get current(): number {        // a getter: read like a property
    return this.balance;
  }
}

const acc = new BankAccount("Ada", "1234").deposit(50).deposit(25);
console.log(acc.owner, acc.current, acc.checkPin("0000"));
// acc.balance;   // error: 'balance' is private
```

```output
Ada 75 false
```

| Modifier | Accessible from |
|---|---|
| `public` (default) | everywhere |
| `protected` | the class and its subclasses |
| `private` | the class only (checked by TypeScript) |
| `#field` | the class only (enforced by JavaScript at run time) |

TypeScript also offers *parameter properties* (`constructor(private name: string)`), which declare and assign a field in one go. They need real compilation by `tsc`, so the examples here assign fields in the constructor body instead.

## Inheritance and abstract classes

```typescript run
abstract class Shape {
  abstract area(): number;              // subclasses must implement it
  describe(): string {
    return `${this.constructor.name} with area ${this.area().toFixed(2)}`;
  }
}

class Rect extends Shape {
  protected w: number;
  protected h: number;
  constructor(w: number, h: number) {
    super();
    this.w = w;
    this.h = h;
  }
  area() { return this.w * this.h; }
}

class Square extends Rect {
  constructor(side: number) {
    super(side, side);
  }
  override describe(): string {
    return "a square: " + super.describe();
  }
}

console.log(new Rect(2, 3).describe());
console.log(new Square(4).describe());
```

```output
Rect with area 6.00
a square: Square with area 16.00
```

## Static members

```typescript run
class IdGenerator {
  static #next = 1;
  static nextId(): number {
    return IdGenerator.#next++;
  }
}

console.log(IdGenerator.nextId(), IdGenerator.nextId(), IdGenerator.nextId());
```

```output
1 2 3
```

```quiz
? What is the difference between `private x` and `#x`?
* private is checked only by TypeScript; #x is private at run time too
- There is none
- #x is public

? What does `abstract area(): number;` require?
- area must return 0
* Every concrete subclass must implement area
- area cannot be called

? What does `override` ask the compiler to check?
* That the method really overrides one in a base class
- That the method is faster
- That the method is static
```

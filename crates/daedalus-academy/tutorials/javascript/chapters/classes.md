# Classes

A class is a template for creating objects with the same properties and methods.

```javascript run
class Dog {
  constructor(name, age) {
    this.name = name;
    this.age = age;
  }

  bark() {
    return `${this.name} says woof!`;
  }
}

const rex = new Dog("Rex", 3);
console.log(rex.bark());
console.log(rex.age, rex instanceof Dog);
```

```output
Rex says woof!
3 true
```

`constructor` runs when `new` creates an object; `this` refers to that object.

## Getters, setters and static members

```javascript run
class Temperature {
  static absoluteZero = -273.15;

  constructor(celsius) {
    this.celsius = celsius;
  }

  get fahrenheit() {
    return this.celsius * 9 / 5 + 32;
  }

  set fahrenheit(f) {
    this.celsius = (f - 32) * 5 / 9;
  }

  static fromKelvin(k) {
    return new Temperature(k + Temperature.absoluteZero);
  }
}

const t = new Temperature(25);
console.log(t.fahrenheit);
t.fahrenheit = 212;
console.log(t.celsius);
console.log(Temperature.fromKelvin(300).celsius.toFixed(2));
```

```output
77
100
26.85
```

## Private fields

Fields starting with `#` can only be used inside the class:

```javascript run
class Counter {
  #count = 0;

  increment() {
    this.#count++;
    return this;
  }

  get value() {
    return this.#count;
  }
}

const c = new Counter().increment().increment();
console.log(c.value);
console.log(Object.keys(c));
```

```output
2
[]
```

Returning `this` from a method allows calls to be *chained*.

## Inheritance

`extends` creates a subclass; `super` calls the parent's constructor or methods:

```javascript run
class Animal {
  constructor(name) {
    this.name = name;
  }
  speak() {
    return `${this.name} makes a sound`;
  }
}

class Cat extends Animal {
  speak() {
    return `${super.speak()}: meow`;
  }
}

class Lion extends Cat {
  constructor(name, pride) {
    super(name);
    this.pride = pride;
  }
  speak() {
    return `${this.name} of the ${this.pride} pride roars`;
  }
}

for (const a of [new Animal("Generic"), new Cat("Tom"), new Lion("Leo", "river")]) {
  console.log(a.speak());
}
```

```output
Generic makes a sound
Tom makes a sound: meow
Leo of the river pride roars
```

## toString

```javascript run
class Point {
  constructor(x, y) {
    this.x = x;
    this.y = y;
  }
  toString() {
    return `(${this.x}, ${this.y})`;
  }
}
console.log(`P = ${new Point(2, 3)}`);
```

```output
P = (2, 3)
```

```quiz
? Which method runs when `new MyClass()` is called?
* constructor
- init
- create

? What makes a class field private?
- The private keyword
* A # at the start of its name
- An underscore at the start of its name

? In a subclass constructor, what must you call before using `this`?
* super(...)
- parent()
- this.init()
```

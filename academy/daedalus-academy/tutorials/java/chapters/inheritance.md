# Inheritance

A class can **extend** another class. The subclass inherits the superclass's fields and methods, and can add new ones or override existing ones.

```java run
public class Main {
    public static void main(String[] args) {
        Animal[] zoo = {new Dog("Rex"), new Cat("Tom"), new Animal("Generic")};
        for (Animal a : zoo) {
            System.out.println(a.name + ": " + a.sound());
        }
    }
}

class Animal {
    protected String name;

    Animal(String name) {
        this.name = name;
    }

    String sound() {
        return "...";
    }
}

class Dog extends Animal {
    Dog(String name) {
        super(name);          // run Animal's constructor first
    }

    @Override
    String sound() {
        return "woof";
    }
}

class Cat extends Animal {
    Cat(String name) {
        super(name);
    }

    @Override
    String sound() {
        return "meow";
    }
}
```

```output
Rex: woof
Tom: meow
Generic: ...
```

![Dog and Cat extend Animal and override sound()](images/inheritance.svg)

## Polymorphism

The array holds `Animal` references, yet each call to `sound()` runs the version of the object's **real** class. This is *polymorphism*: code written for `Animal` works with every kind of animal, including ones added later.

## super

`super(...)` calls the superclass constructor, and it must come first. `super.method()` calls the superclass's version of an overridden method:

```java run
public class Main {
    public static void main(String[] args) {
        System.out.println(new Manager("Ada", 5000).pay());
    }
}

class Employee {
    String name;
    double salary;

    Employee(String name, double salary) {
        this.name = name;
        this.salary = salary;
    }

    double pay() {
        return salary;
    }
}

class Manager extends Employee {
    Manager(String name, double salary) {
        super(name, salary);
    }

    @Override
    double pay() {
        return super.pay() * 1.1;   // the normal pay plus a bonus
    }
}
```

```output
5500.0
```

## @Override and final

`@Override` asks the compiler to check that you really override a method; a typo in the name becomes an error instead of a new method. A `final` method cannot be overridden, and a `final` class cannot be extended.

## Object

Every class extends `Object` in the end, which is where `toString`, `equals` and `hashCode` come from. Java allows only **one** superclass; to share behaviour across unrelated classes, use interfaces (next chapter).

```quiz
? In the zoo example, which sound() runs for a Dog stored in an Animal variable?
- Animal's
* Dog's
- Neither: it does not compile

? Where must `super(name)` appear in a constructor?
* As the first statement
- Anywhere in the constructor
- At the end

? How many classes can a Java class extend directly?
* One
- Two
- Any number
```

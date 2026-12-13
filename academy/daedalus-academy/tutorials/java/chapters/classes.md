# Classes and Objects

A **class** is a blueprint. An **object** is one thing built from it, with its own values for the class's fields.

```java run
public class Main {
    public static void main(String[] args) {
        Dog rex = new Dog();
        rex.name = "Rex";
        rex.age = 3;

        Dog fido = new Dog();
        fido.name = "Fido";
        fido.age = 7;

        rex.bark();
        fido.bark();
        System.out.println(fido.humanYears());
    }
}

class Dog {
    String name;   // fields: each object has its own
    int age;

    void bark() {  // a method: uses this object's fields
        System.out.println(name + " says woof");
    }

    int humanYears() {
        return age * 7;
    }
}
```

```output
Rex says woof
Fido says woof
49
```

![One class, many objects, each with its own fields](images/class-objects.svg)

`new Dog()` creates an object on the heap and returns a reference to it. The methods have no `static`, so you call them on an object: `rex.bark()`.

## this

Inside a method, `this` is the object the method was called on. You need it when a parameter has the same name as a field:

```java run
public class Main {
    public static void main(String[] args) {
        Counter c = new Counter();
        c.add(5);
        c.add(3);
        System.out.println(c.total);
    }
}

class Counter {
    int total;

    void add(int total) {
        this.total += total;   // this.total is the field
    }
}
```

```output
8
```

## static members

A `static` field is shared by all objects of the class; a normal field belongs to each object:

```java run
public class Main {
    public static void main(String[] args) {
        new Ticket();
        new Ticket();
        Ticket t = new Ticket();
        System.out.println("tickets sold: " + Ticket.sold);
        System.out.println("this ticket: #" + t.number);
    }
}

class Ticket {
    static int sold = 0;   // one for the whole class
    int number;            // one per ticket

    Ticket() {
        sold++;
        number = sold;
    }
}
```

```output
tickets sold: 3
this ticket: #3
```

## toString

Every class inherits a `toString` method that `println` calls. Override it to print something useful:

```java run
public class Main {
    public static void main(String[] args) {
        System.out.println(new Point(2, 3));
    }
}

class Point {
    int x, y;

    Point(int x, int y) {
        this.x = x;
        this.y = y;
    }

    @Override
    public String toString() {
        return "(" + x + ", " + y + ")";
    }
}
```

```output
(2, 3)
```

```quiz
? What does `new Dog()` do?
* Creates a Dog object and returns a reference to it
- Declares the Dog class
- Copies an existing Dog

? Two Dog objects each set `name`. Do they share the field?
- Yes, fields are shared
* No, each object has its own fields
- Only if the field is public

? What is special about a static field?
- It cannot change
* One copy is shared by the whole class
- It is private
```

# Interfaces and Abstract Classes

## Interfaces

An **interface** lists methods that a class promises to provide. A class can implement many interfaces, even though it can extend only one class.

```java run
import java.util.List;

public class Main {
    public static void main(String[] args) {
        List<Shape> shapes = List.of(new Circle(1), new Rect(2, 3), new Circle(0.5));
        double total = 0;
        for (Shape s : shapes) {
            System.out.printf("%s: %.2f%n", s.name(), s.area());
            total += s.area();
        }
        System.out.printf("total: %.2f%n", total);
    }
}

interface Shape {
    double area();

    default String name() {           // a default implementation
        return getClass().getSimpleName();
    }
}

class Circle implements Shape {
    private final double r;
    Circle(double r) { this.r = r; }
    public double area() { return Math.PI * r * r; }
}

class Rect implements Shape {
    private final double w, h;
    Rect(double w, double h) { this.w = w; this.h = h; }
    public double area() { return w * h; }
}
```

```output
Circle: 3.14
Rect: 6.00
Circle: 0.79
total: 9.93
```

Code that only needs "something with an area" depends on `Shape`, not on `Circle` or `Rect`. You can add a `Triangle` later without changing it.

## Abstract classes

An `abstract` class cannot be created with `new`. It can hold fields, constructors and finished methods, plus `abstract` methods that subclasses must fill in:

```java run
public class Main {
    public static void main(String[] args) {
        Report r = new SalesReport();
        r.print();
    }
}

abstract class Report {
    // the overall steps are fixed here...
    void print() {
        System.out.println("== " + title() + " ==");
        System.out.println(body());
        System.out.println("-- end --");
    }

    // ...and subclasses supply the details
    abstract String title();
    abstract String body();
}

class SalesReport extends Report {
    String title() { return "Sales"; }
    String body() { return "42 units sold"; }
}
```

```output
== Sales ==
42 units sold
-- end --
```

## Which one?

| | Interface | Abstract class |
|---|---|---|
| A class can have | many | one |
| Fields | constants only | any |
| Constructors | no | yes |
| Use it for | a capability ("can be sorted", "has an area") | a shared base with common state |

## Functional interfaces

An interface with exactly one abstract method can be implemented with a lambda. `Comparator`, `Runnable` and the ones in `java.util.function` are examples:

```java run
import java.util.Arrays;

public class Main {
    public static void main(String[] args) {
        String[] words = {"pear", "fig", "banana"};
        Arrays.sort(words, (a, b) -> a.length() - b.length());
        System.out.println(Arrays.toString(words));
    }
}
```

```output
[fig, pear, banana]
```

```quiz
? How many interfaces can one class implement?
- One
- Two
* Any number

? Can you write `new Report()` when Report is abstract?
- Yes
* No, abstract classes cannot be instantiated
- Only inside the same file

? What is a default method in an interface?
* A method with a body that implementing classes get for free
- The method that runs first
- A method that cannot be overridden
```

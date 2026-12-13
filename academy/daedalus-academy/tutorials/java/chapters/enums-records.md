# Enums and Records

## enum

An `enum` is a type with a fixed set of named values. Unlike integer constants, the compiler checks them, and they work naturally with `switch`:

```java run
public class Main {
    enum Level { LOW, MEDIUM, HIGH }

    public static void main(String[] args) {
        Level l = Level.MEDIUM;
        System.out.println(l);
        System.out.println(l.ordinal());
        String advice = switch (l) {
            case LOW -> "relax";
            case MEDIUM -> "pay attention";
            case HIGH -> "act now";
        };
        System.out.println(advice);
        for (Level each : Level.values()) {
            System.out.print(each + " ");
        }
        System.out.println();
    }
}
```

```output
MEDIUM
1
pay attention
LOW MEDIUM HIGH 
```

The `switch` needs no `default`: the compiler knows every value is covered.

## Enums with fields

Enums are classes, so they can have fields, constructors and methods:

```java run
public class Main {
    enum Planet {
        MERCURY(0.38), EARTH(1.0), JUPITER(2.53);

        private final double gravity;

        Planet(double gravity) {
            this.gravity = gravity;
        }

        double weigh(double kg) {
            return kg * gravity;
        }
    }

    public static void main(String[] args) {
        for (Planet p : Planet.values()) {
            System.out.printf("%-8s %6.1f%n", p, p.weigh(70));
        }
    }
}
```

```output
MERCURY    26.6
EARTH      70.0
JUPITER   177.1
```

## Records

A `record` is a class whose job is to carry data. One line gives you private final fields, a constructor, accessors, `equals`, `hashCode` and `toString`:

```java run
public class Main {
    record Point(int x, int y) {
        double distance() {
            return Math.sqrt(x * x + y * y);
        }
    }

    public static void main(String[] args) {
        Point p = new Point(3, 4);
        System.out.println(p);
        System.out.println(p.x() + " " + p.y());
        System.out.println(p.distance());
        System.out.println(p.equals(new Point(3, 4)));
    }
}
```

```output
Point[x=3, y=4]
3 4
5.0
true
```

Accessors are named after the fields (`x()`, not `getX()`), and records are immutable.

## Checking values in a record

A *compact constructor* validates the values before the fields are set:

```java run
public class Main {
    record Range(int from, int to) {
        Range {
            if (from > to) throw new IllegalArgumentException(from + " > " + to);
        }
    }

    public static void main(String[] args) {
        System.out.println(new Range(1, 5));
        try {
            new Range(9, 2);
        } catch (IllegalArgumentException e) {
            System.out.println("invalid: " + e.getMessage());
        }
    }
}
```

```output
Range[from=1, to=5]
invalid: 9 > 2
```

## Records and patterns

Record patterns take a record apart inside `switch` or `instanceof`:

```java run
public class Main {
    sealed interface Shape permits Circle, Square {}
    record Circle(double r) implements Shape {}
    record Square(double side) implements Shape {}

    static double area(Shape s) {
        return switch (s) {
            case Circle(double r) -> Math.PI * r * r;
            case Square(double side) -> side * side;
        };
    }

    public static void main(String[] args) {
        System.out.printf("%.2f %.2f%n", area(new Circle(1)), area(new Square(3)));
    }
}
```

```output
3.14 9.00
```

`sealed` limits which classes may implement `Shape`, so the `switch` needs no `default`.

```quiz
? Which methods does a record generate for you?
- Only a constructor
* Constructor, accessors, equals, hashCode and toString
- Setters for every field

? What does `Level.MEDIUM.ordinal()` return for `enum Level { LOW, MEDIUM, HIGH }`?
- 2
* 1
- "MEDIUM"

? Why does a switch over a sealed interface need no default branch?
* The compiler knows every permitted type is covered
- Sealed types cannot be null
- default is not allowed with records
```

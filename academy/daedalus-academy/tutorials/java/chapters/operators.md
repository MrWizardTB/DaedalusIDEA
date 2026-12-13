# Operators

## Arithmetic

```java run
public class Main {
    public static void main(String[] args) {
        int a = 17, b = 5;
        System.out.println(a + b);
        System.out.println(a / b);      // integer division
        System.out.println(a % b);      // remainder
        System.out.println(a / 5.0);    // decimal division
        System.out.println(Math.pow(2, 10));
    }
}
```

```output
22
3
2
3.4
1024.0
```

When both operands are integers, `/` throws away the fraction. Make one side a `double` to get a decimal result.

## Increment and compound assignment

`x++` adds one after the value is used; `++x` adds one before. `x += 5` is short for `x = x + 5`.

```java run
public class Main {
    public static void main(String[] args) {
        int x = 5;
        int a = x++;
        int b = ++x;
        x *= 10;
        System.out.println(a + " " + b + " " + x);
    }
}
```

```output
5 7 70
```

## Comparison and logic

Comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`) produce a `boolean`. `&&` and `||` stop as soon as the answer is known (*short-circuit*), so the right side may never run:

```java run
public class Main {
    public static void main(String[] args) {
        String name = null;
        // the right side is skipped because name == null is true
        boolean empty = name == null || name.isEmpty();
        System.out.println(empty);

        int age = 25;
        System.out.println(age >= 18 && age < 65);
        System.out.println(!(age > 30));
    }
}
```

```output
true
true
true
```

Without short-circuiting, `name.isEmpty()` would throw a `NullPointerException`.

## Overflow

Integer arithmetic wraps around silently when it goes past the limit. Use `long`, or `Math.addExact` to get an error instead:

```java run
public class Main {
    public static void main(String[] args) {
        int max = Integer.MAX_VALUE;
        System.out.println(max);
        System.out.println(max + 1);
        try {
            Math.addExact(max, 1);
        } catch (ArithmeticException e) {
            System.out.println("caught: " + e.getMessage());
        }
    }
}
```

```output
2147483647
-2147483648
caught: integer overflow
```

## The ternary operator

`condition ? a : b` picks one of two values:

```java run
public class Main {
    public static void main(String[] args) {
        int stock = 0;
        String label = stock > 0 ? "in stock" : "sold out";
        System.out.println(label);
    }
}
```

```output
sold out
```

```quiz
? What is `7 / 2` in Java?
- 3.5
* 3
- 4

? Why does `name == null || name.isEmpty()` not crash when name is null?
* || stops after the left side is true, so isEmpty() never runs
- isEmpty() accepts null
- Java skips methods on null

? What is `Integer.MAX_VALUE + 1`?
- An error
- 2147483648
* Integer.MIN_VALUE (it wraps around)
```

# Variables and Types

Every Java variable has a type, fixed when you declare it.

```java run
public class Main {
    public static void main(String[] args) {
        int age = 30;
        double price = 19.99;
        boolean member = true;
        char grade = 'A';
        String name = "Ada";
        System.out.println(name + " " + age + " " + price + " " + member + " " + grade);
    }
}
```

```output
Ada 30 19.99 true A
```

## Primitive types

Java has eight *primitive* types. They hold plain values, not objects:

| Type | Size | Range / use |
|---|---|---|
| `byte` | 8 bits | -128 to 127 |
| `short` | 16 bits | about ±32 thousand |
| `int` | 32 bits | about ±2.1 billion, the default for integers |
| `long` | 64 bits | very large integers, written `5_000_000_000L` |
| `float` | 32 bits | decimal, ~7 digits, written `1.5f` |
| `double` | 64 bits | decimal, ~15 digits, the default |
| `char` | 16 bits | one UTF-16 character |
| `boolean` | — | `true` or `false` |

Unlike C, these sizes are the same on every platform.

## Reference types

Everything else (`String`, arrays, your own classes) is a **reference type**: the variable holds a reference to an object that lives on the heap.

![A primitive holds its value; a reference points to an object](images/primitive-reference.svg)

```java run
public class Main {
    public static void main(String[] args) {
        int a = 5;
        int b = a;      // copies the value
        b = 9;
        System.out.println("a=" + a + " b=" + b);

        int[] x = {1, 2, 3};
        int[] y = x;    // copies the reference: same array
        y[0] = 99;
        System.out.println("x[0]=" + x[0]);
    }
}
```

```output
a=5 b=9
x[0]=99
```

## var

With `var`, the compiler works out the type from the value. The variable is still statically typed:

```java run
public class Main {
    public static void main(String[] args) {
        var count = 10;          // int
        var title = "Report";    // String
        var ratio = count / 4.0; // double
        System.out.println(title + ": " + ratio);
    }
}
```

```output
Report: 2.5
```

## final and casting

`final` makes a variable unchangeable after it is set. Converting to a smaller type needs an explicit *cast*, and may lose information:

```java run
public class Main {
    public static void main(String[] args) {
        final double TAX = 0.2;
        double total = 10.75;
        int whole = (int) total;       // drops the decimals
        long big = whole;              // widening: no cast needed
        System.out.println(whole + " " + big + " " + total * TAX);
    }
}
```

```output
10 10 2.15
```

```quiz
? Which type would you use for true/false?
- int
* boolean
- char

? `int[] y = x; y[0] = 99;` What happens to `x[0]`?
* It becomes 99, because x and y refer to the same array
- It stays the same, because y is a copy
- The code does not compile

? What does `(int) 9.99` give?
- 10
* 9
- 9.99
```

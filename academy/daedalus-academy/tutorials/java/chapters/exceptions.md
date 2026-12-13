# Exceptions

When something goes wrong at run time (a missing file, bad input, dividing by zero), Java **throws** an exception. If nothing catches it, the program stops and prints a stack trace.

```java run
public class Main {
    public static void main(String[] args) {
        try {
            int[] a = {1, 2, 3};
            System.out.println(a[5]);
            System.out.println("never printed");
        } catch (ArrayIndexOutOfBoundsException e) {
            System.out.println("caught: " + e.getMessage());
        } finally {
            System.out.println("finally always runs");
        }
        System.out.println("the program goes on");
    }
}
```

```output
caught: Index 5 out of bounds for length 3
finally always runs
the program goes on
```

![An exception travels up the call stack until a catch handles it](images/exception-stack.svg)

## Several catch blocks

```java run
public class Main {
    static int parse(String s) {
        try {
            return 100 / Integer.parseInt(s);
        } catch (NumberFormatException e) {
            System.out.println("not a number: " + s);
        } catch (ArithmeticException e) {
            System.out.println("cannot divide by zero");
        }
        return -1;
    }

    public static void main(String[] args) {
        System.out.println(parse("4"));
        System.out.println(parse("abc"));
        System.out.println(parse("0"));
    }
}
```

```output
25
not a number: abc
-1
cannot divide by zero
-1
```

## Throwing your own

Use `throw` to signal that a method cannot do its job, with a message that says why:

```java run
public class Main {
    static double sqrt(double x) {
        if (x < 0) {
            throw new IllegalArgumentException("negative input: " + x);
        }
        return Math.sqrt(x);
    }

    public static void main(String[] args) {
        System.out.println(sqrt(9));
        try {
            sqrt(-1);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
3.0
negative input: -1.0
```

## Checked and unchecked

| Kind | Examples | Rule |
|---|---|---|
| **checked** (extends `Exception`) | `IOException` | must be caught or declared with `throws` |
| **unchecked** (extends `RuntimeException`) | `NullPointerException`, `IllegalArgumentException` | no rule; usually programming errors |

A method that may throw a checked exception says so:

```java
String read(Path p) throws IOException { … }
```

## try-with-resources

Files, sockets and database connections must be closed. Declared in `try ( … )`, they are closed automatically, even when an exception is thrown:

```java run
import java.io.*;
import java.nio.file.*;

public class Main {
    public static void main(String[] args) throws IOException {
        Path file = Path.of("notes.txt");
        Files.writeString(file, "line one\nline two\n");
        try (BufferedReader in = Files.newBufferedReader(file)) {
            String line;
            while ((line = in.readLine()) != null) {
                System.out.println("> " + line);
            }
        }
        Files.delete(file);
    }
}
```

```output
> line one
> line two
```

## Custom exceptions

```java run
public class Main {
    static class OutOfStockException extends Exception {
        OutOfStockException(String item) {
            super(item + " is out of stock");
        }
    }

    static void order(String item, int stock) throws OutOfStockException {
        if (stock == 0) throw new OutOfStockException(item);
        System.out.println("ordered " + item);
    }

    public static void main(String[] args) {
        try {
            order("tea", 4);
            order("jam", 0);
        } catch (OutOfStockException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
ordered tea
jam is out of stock
```

```quiz
? When does a finally block run?
- Only when an exception was thrown
- Only when no exception was thrown
* Always, whether or not an exception was thrown

? Which exception must be caught or declared with throws?
* IOException (a checked exception)
- NullPointerException
- IllegalArgumentException

? What does try-with-resources do for you?
- Retries the code on failure
* Closes the resources automatically
- Hides the exception
```

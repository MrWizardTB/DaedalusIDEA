# Program Structure

```java run
// A class groups related code. Main holds the entry point.
public class Main {

    // A method: static means it belongs to the class itself.
    static int square(int n) {
        return n * n;
    }

    public static void main(String[] args) {
        int x = 6;                          // statements end with ;
        System.out.println(x + " squared is " + square(x));
    }
}
```

```output
6 squared is 36
```

## The pieces of `main`

| Word | Meaning |
|---|---|
| `public` | callable from anywhere (the JVM must reach it) |
| `static` | belongs to the class, so no object is needed to call it |
| `void` | returns nothing |
| `String[] args` | the command-line arguments |

## Blocks, statements and comments

- Braces `{ }` group statements into blocks: class bodies, method bodies, loop bodies.
- Every statement ends with `;`.
- `//` starts a line comment, `/* … */` a block comment, and `/** … */` a documentation comment that tools turn into API docs.

## Naming conventions

Java code follows strong conventions, and other developers expect them:

| Kind | Style | Example |
|---|---|---|
| class, interface, record | PascalCase | `BankAccount` |
| method, variable | camelCase | `totalPrice` |
| constant | UPPER_SNAKE_CASE | `MAX_SIZE` |
| package | lowercase | `com.example.shop` |

Names are case-sensitive, so `total` and `Total` are different.

## Printing

`System.out.println` ends the line; `System.out.print` does not; `System.out.printf` formats like C's printf:

```java run
public class Main {
    public static void main(String[] args) {
        System.out.print("no newline, ");
        System.out.println("then a newline");
        System.out.printf("%s has %d items costing %.2f%n", "cart", 3, 12.5);
    }
}
```

```output
no newline, then a newline
cart has 3 items costing 12.50
```

`%n` is the platform's line separator.

```quiz
? Why is `main` static?
* The JVM can call it without creating an object first
- So it runs faster
- Static methods cannot have errors

? Which name follows Java conventions for a class?
- bank_account
- bankAccount
* BankAccount

? What is the difference between print and println?
- println is faster
* println ends the line, print does not
- print only prints numbers
```

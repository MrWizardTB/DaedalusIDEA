# if and switch

## if, else if, else

```java run
public class Main {
    public static void main(String[] args) {
        int score = 78;
        String grade;
        if (score >= 90) {
            grade = "A";
        } else if (score >= 80) {
            grade = "B";
        } else if (score >= 70) {
            grade = "C";
        } else {
            grade = "F";
        }
        System.out.println(grade);
    }
}
```

```output
C
```

The condition must be a `boolean`. Unlike C, `if (count)` with an `int` does not compile; write `if (count != 0)`.

## switch expressions

Modern Java's `switch` with arrows is an **expression**: it produces a value, has no fall-through, and needs no `break`.

```java run
public class Main {
    public static void main(String[] args) {
        String day = "SAT";
        String kind = switch (day) {
            case "SAT", "SUN" -> "weekend";
            case "MON", "TUE", "WED", "THU", "FRI" -> "weekday";
            default -> "unknown";
        };
        System.out.println(kind);

        int month = 2;
        int days = switch (month) {
            case 2 -> 28;
            case 4, 6, 9, 11 -> 30;
            default -> 31;
        };
        System.out.println(days);
    }
}
```

```output
weekend
28
```

You can switch on `int`, `char`, `String` and `enum` values. Use a block with `yield` when a branch needs several statements:

```java run
public class Main {
    public static void main(String[] args) {
        int code = 404;
        String msg = switch (code) {
            case 200 -> "OK";
            case 404 -> {
                String base = "Not Found";
                yield base + " (check the URL)";
            }
            default -> "Other";
        };
        System.out.println(msg);
    }
}
```

```output
Not Found (check the URL)
```

## Pattern matching

`instanceof` can test a type and name the result in one step, and `switch` can match on types:

```java run
public class Main {
    static String describe(Object o) {
        return switch (o) {
            case Integer i when i < 0 -> "negative int " + i;
            case Integer i -> "int " + i;
            case String s -> "string of length " + s.length();
            default -> "something else";
        };
    }

    public static void main(String[] args) {
        Object value = "hello";
        if (value instanceof String s) {
            System.out.println(s.toUpperCase());
        }
        System.out.println(describe(-3));
        System.out.println(describe(42));
        System.out.println(describe("maze"));
        System.out.println(describe(2.5));
    }
}
```

```output
HELLO
negative int -3
int 42
string of length 4
something else
```

```quiz
? Does `if (5)` compile in Java?
- Yes, any non-zero number is true
* No, the condition must be a boolean
- Only inside main

? Do arrow-style switch cases fall through to the next case?
- Yes, unless you write break
* No, only the matching branch runs
- Only for strings

? What does `yield` do inside a switch expression block?
* Gives the value of that branch
- Ends the program
- Skips to the default case
```

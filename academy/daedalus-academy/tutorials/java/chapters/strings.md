# Strings

A `String` is an immutable sequence of characters. Every method that seems to change a string actually returns a new one.

```java run
public class Main {
    public static void main(String[] args) {
        String s = "Labyrinth";
        System.out.println(s.length());
        System.out.println(s.charAt(0));
        System.out.println(s.toUpperCase());
        System.out.println(s.substring(0, 4));
        System.out.println(s.indexOf("rinth"));
        System.out.println(s.replace("y", "i"));
        System.out.println(s);   // unchanged
    }
}
```

```output
9
L
LABYRINTH
Laby
4
Labirinth
Labyrinth
```

## Comparing strings

`==` checks whether two variables refer to the **same object**. To compare text, use `equals` (or `equalsIgnoreCase`):

```java run
public class Main {
    public static void main(String[] args) {
        String a = "java";
        String b = new String("java");
        System.out.println(a == b);
        System.out.println(a.equals(b));
        System.out.println("JAVA".equalsIgnoreCase(a));
        System.out.println("apple".compareTo("banana") < 0);
    }
}
```

```output
false
true
true
true
```

![== compares references; equals compares the characters](images/string-equals.svg)

## Joining and formatting

```java run
public class Main {
    public static void main(String[] args) {
        String name = "Ada";
        int items = 3;
        System.out.println("Hi " + name + ", you have " + items + " items");
        System.out.println(String.format("%-6s|%5.1f", "tea", 2.5));
        System.out.println("%s owes %d".formatted(name, 12));
        System.out.println(String.join(", ", "red", "green", "blue"));
    }
}
```

```output
Hi Ada, you have 3 items
tea   |  2.5
Ada owes 12
red, green, blue
```

## StringBuilder

Because strings are immutable, building one with `+=` in a loop makes a new string every time. `StringBuilder` grows one buffer instead:

```java run
public class Main {
    public static void main(String[] args) {
        var sb = new StringBuilder();
        for (int i = 1; i <= 5; i++) {
            sb.append(i);
            if (i < 5) sb.append("-");
        }
        System.out.println(sb.toString());
        System.out.println(sb.reverse());
    }
}
```

```output
1-2-3-4-5
5-4-3-2-1
```

## Text blocks

Triple quotes write multi-line strings without `\n` everywhere:

```java run
public class Main {
    public static void main(String[] args) {
        String json = """
            {
              "name": "Ada",
              "role": "engineer"
            }
            """;
        System.out.print(json);
    }
}
```

```output
{
  "name": "Ada",
  "role": "engineer"
}
```

## Splitting and trimming

```java run
public class Main {
    public static void main(String[] args) {
        String line = "  apple, pear ,plum  ";
        for (String part : line.trim().split(",")) {
            System.out.println("[" + part.strip() + "]");
        }
        System.out.println("".isEmpty() + " " + "  ".isBlank());
    }
}
```

```output
[apple]
[pear]
[plum]
true true
```

```quiz
? After `s.toUpperCase();` (result not stored), what is s?
* Unchanged, because strings are immutable
- In upper case
- Empty

? How should you check that two strings have the same text?
- a == b
* a.equals(b)
- a.compareTo(b) == 1

? Why use StringBuilder in a loop?
- It is the only way to add numbers to text
* It changes one buffer instead of creating a new String each time
- Strings cannot be used in loops
```

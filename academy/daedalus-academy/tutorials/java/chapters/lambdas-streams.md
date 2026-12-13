# Lambdas and Streams

## Lambdas

A **lambda** is a short, unnamed function: `(parameters) -> expression`. You can pass it wherever Java expects a *functional interface* (an interface with one abstract method).

```java run
import java.util.*;
import java.util.function.*;

public class Main {
    public static void main(String[] args) {
        Function<Integer, Integer> square = x -> x * x;
        Predicate<String> isLong = s -> s.length() > 4;
        BiFunction<Integer, Integer, Integer> add = (a, b) -> a + b;

        System.out.println(square.apply(7));
        System.out.println(isLong.test("maze") + " " + isLong.test("labyrinth"));
        System.out.println(add.apply(2, 3));

        List<String> names = new ArrayList<>(List.of("Grace", "Ada", "Linus"));
        names.sort(Comparator.comparing(String::length));   // a method reference
        names.forEach(n -> System.out.println("- " + n));
    }
}
```

```output
49
false true
5
- Ada
- Grace
- Linus
```

`String::length` is a **method reference**, a shorter way to write `s -> s.length()`.

## Streams

A stream processes a sequence of values in a pipeline: a **source**, then any number of **intermediate** steps (`filter`, `map`, `sorted`), then one **terminal** step (`toList`, `sum`, `count`) that produces the result.

![A stream pipeline: source, filter, map, collect](images/stream.svg)

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        List<Integer> nums = List.of(5, 12, 7, 20, 3, 18);

        List<Integer> result = nums.stream()
            .filter(n -> n > 6)
            .map(n -> n * 10)
            .sorted()
            .toList();
        System.out.println(result);

        int sumOfEvens = nums.stream().filter(n -> n % 2 == 0).mapToInt(n -> n).sum();
        System.out.println(sumOfEvens);
        System.out.println(nums.stream().anyMatch(n -> n > 19));
    }
}
```

```output
[70, 120, 180, 200]
50
true
```

Streams do not change the original list, and nothing happens until the terminal step runs.

## Grouping and joining

```java run
import java.util.*;
import java.util.stream.*;

public class Main {
    record Book(String title, String genre, int pages) {}

    public static void main(String[] args) {
        List<Book> books = List.of(
            new Book("Dune", "sci-fi", 412),
            new Book("Emma", "classic", 474),
            new Book("Solaris", "sci-fi", 204),
            new Book("Persuasion", "classic", 249));

        Map<String, List<String>> byGenre = books.stream()
            .collect(Collectors.groupingBy(Book::genre, TreeMap::new,
                Collectors.mapping(Book::title, Collectors.toList())));
        System.out.println(byGenre);

        String titles = books.stream()
            .map(Book::title)
            .collect(Collectors.joining(", "));
        System.out.println(titles);

        double avg = books.stream().mapToInt(Book::pages).average().orElse(0);
        System.out.printf("average pages: %.1f%n", avg);
    }
}
```

```output
{classic=[Emma, Persuasion], sci-fi=[Dune, Solaris]}
Dune, Emma, Solaris, Persuasion
average pages: 334.8
```

## Optional

Some stream steps may find nothing, so they return an `Optional`, a box that is either empty or holds a value. It makes "no result" explicit instead of returning `null`:

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        List<String> words = List.of("apple", "banana", "cherry");
        Optional<String> b = words.stream().filter(w -> w.startsWith("b")).findFirst();
        Optional<String> z = words.stream().filter(w -> w.startsWith("z")).findFirst();
        System.out.println(b.orElse("none"));
        System.out.println(z.orElse("none"));
        System.out.println(z.isPresent());
    }
}
```

```output
banana
none
false
```

```quiz
? What is `String::length`?
- A field of String
* A method reference, short for s -> s.length()
- A way to make a String

? When does a stream pipeline actually run?
- When filter is called
* When the terminal operation (like toList) is called
- When the list is created

? What does `findFirst()` return when no element matches?
- null
- It throws an exception
* An empty Optional
```

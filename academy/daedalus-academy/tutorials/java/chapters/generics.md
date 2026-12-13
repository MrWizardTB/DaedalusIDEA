# Generics

Generics let a class or method work with *any* type while the compiler still checks types. `List<String>` is a list that only accepts strings.

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        List<String> names = new ArrayList<>();
        names.add("Ada");
        // names.add(42);   // compile error: 42 is not a String
        String first = names.get(0);   // no cast needed
        System.out.println(first.toUpperCase());
    }
}
```

```output
ADA
```

Without generics you would get back an `Object` and need a cast, and a wrong type would only fail at run time.

## A generic class

`<T>` is a *type parameter*: a placeholder that is filled in when the class is used.

```java run
public class Main {
    static class Box<T> {
        private T value;

        Box(T value) { this.value = value; }
        T get() { return value; }
        void set(T value) { this.value = value; }
    }

    record Pair<A, B>(A first, B second) {}

    public static void main(String[] args) {
        Box<Integer> n = new Box<>(41);
        n.set(n.get() + 1);
        System.out.println(n.get());

        Box<String> s = new Box<>("maze");
        System.out.println(s.get().length());

        var p = new Pair<>("age", 36);
        System.out.println(p.first() + "=" + p.second());
    }
}
```

```output
42
4
age=36
```

## Generic methods

A method can have its own type parameters, written before the return type:

```java run
import java.util.*;

public class Main {
    static <T> T lastOf(List<T> list) {
        return list.get(list.size() - 1);
    }

    static <T extends Comparable<T>> T largest(List<T> list) {
        T best = list.get(0);
        for (T x : list) {
            if (x.compareTo(best) > 0) best = x;
        }
        return best;
    }

    public static void main(String[] args) {
        System.out.println(lastOf(List.of("a", "b", "c")));
        System.out.println(largest(List.of(3, 9, 4)));
        System.out.println(largest(List.of("pear", "apple", "zucchini")));
    }
}
```

```output
c
9
zucchini
```

`T extends Comparable<T>` is a **bound**: `T` can be any type that can be compared, which is what `compareTo` needs.

## Wildcards

`List<? extends Number>` accepts a list of `Integer`, `Double` or any other `Number`. Use it for parameters you only read from:

```java run
import java.util.*;

public class Main {
    static double sum(List<? extends Number> nums) {
        double total = 0;
        for (Number n : nums) total += n.doubleValue();
        return total;
    }

    public static void main(String[] args) {
        System.out.println(sum(List.of(1, 2, 3)));
        System.out.println(sum(List.of(1.5, 2.5)));
    }
}
```

```output
6.0
4.0
```

## Type erasure

Generics are checked by the compiler and then removed: at run time a `List<String>` is just a `List`. That is why you cannot write `new T()` or check `x instanceof List<String>`.

```quiz
? What does the compiler do with `names.add(42)` on a `List<String>`?
- Converts 42 to "42"
* Reports a compile error
- Throws an exception at run time

? What does `<T extends Comparable<T>>` mean?
* T can be any type whose values can be compared with each other
- T must be a subclass of a class called T
- T must be a number

? Why can't you write `new T()` inside a generic class?
- T is always abstract
* The type parameter is erased at run time
- Generic classes cannot create objects
```

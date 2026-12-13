# Collections: List, Set, Map

The `java.util` package has ready-made data structures. The three you will use most are **List**, **Set** and **Map**.

![List keeps order, Set keeps one of each, Map links keys to values](images/collections.svg)

## List

An ordered sequence that can grow. `ArrayList` is the everyday choice:

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        List<String> todo = new ArrayList<>();
        todo.add("write");
        todo.add("test");
        todo.add(0, "plan");          // insert at an index
        System.out.println(todo);
        System.out.println(todo.get(1) + " " + todo.size());
        todo.remove("test");
        System.out.println(todo.contains("test"));
        Collections.sort(todo);
        System.out.println(todo);
    }
}
```

```output
[plan, write, test]
write 3
false
[plan, write]
```

`List.of(...)` makes a fixed, read-only list; adding to it throws an exception.

## Set

A set holds each value at most once. `HashSet` is fast but has no order; `TreeSet` keeps values sorted:

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        Set<String> tags = new TreeSet<>();
        for (String t : new String[]{"java", "jvm", "java", "oop", "jvm"}) {
            tags.add(t);
        }
        System.out.println(tags);
        System.out.println(tags.size());
        System.out.println(tags.add("oop"));   // false: already there
    }
}
```

```output
[java, jvm, oop]
3
false
```

## Map

A map links **keys** to **values**. Each key appears once:

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        Map<String, Integer> stock = new TreeMap<>();
        stock.put("apples", 10);
        stock.put("pears", 4);
        stock.put("apples", 12);      // replaces the old value
        System.out.println(stock);
        System.out.println(stock.get("pears"));
        System.out.println(stock.getOrDefault("plums", 0));

        for (Map.Entry<String, Integer> e : stock.entrySet()) {
            System.out.println(e.getKey() + " -> " + e.getValue());
        }
    }
}
```

```output
{apples=12, pears=4}
4
0
apples -> 12
pears -> 4
```

## Counting with merge

```java run
import java.util.*;

public class Main {
    public static void main(String[] args) {
        String text = "the cat and the hat and the bat";
        Map<String, Integer> counts = new TreeMap<>();
        for (String w : text.split(" ")) {
            counts.merge(w, 1, Integer::sum);
        }
        System.out.println(counts);
    }
}
```

```output
{and=2, bat=1, cat=1, hat=1, the=3}
```

## Which implementation?

| Interface | Usual choice | Sorted | Keeps insertion order |
|---|---|---|---|
| `List` | `ArrayList` | — | `ArrayList`, `LinkedList` |
| `Set` | `HashSet` | `TreeSet` | `LinkedHashSet` |
| `Map` | `HashMap` | `TreeMap` | `LinkedHashMap` |

Declare variables with the interface (`List<String> x = new ArrayList<>()`), so you can change the implementation later.

## Primitives in collections

Collections hold objects, so `int` values are stored as `Integer` (*boxing*). Java does the conversion for you, but compare boxed values with `equals`, not `==`.

```quiz
? Which collection automatically removes duplicates?
- ArrayList
* HashSet
- LinkedList

? What happens on `map.put("apples", 12)` when "apples" already exists?
- A second "apples" entry is added
* The old value is replaced
- An exception is thrown

? Why declare `List<String> x = new ArrayList<>()` rather than `ArrayList<String> x`?
* Code depends on the interface, so the implementation can change later
- ArrayList cannot be a variable type
- It uses less memory
```

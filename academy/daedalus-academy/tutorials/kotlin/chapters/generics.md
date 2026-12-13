# Generics

**Generics** let one class or function work with many types while keeping type safety. `List<String>` and `Map<String, Int>` are generic types.

```kotlin run
class Box<T>(val value: T) {
    fun <R> map(f: (T) -> R): Box<R> = Box(f(value))
    override fun toString() = "Box($value)"
}

fun <T> firstOrDefault(items: List<T>, default: T): T = items.firstOrNull() ?: default

fun main() {
    val box = Box("gift")
    println(box)
    println(box.map { it.length })
    println(firstOrDefault(listOf(3, 4), 0))
    println(firstOrDefault(emptyList(), "none"))
}
```

```output
Box(gift)
Box(4)
3
none
```

## Constraints

`<T : Comparable<T>>` limits `T` to types that can be compared, so the function may call `compareTo` (or use `>`):

```kotlin run
fun <T : Comparable<T>> largest(items: List<T>): T {
    var best = items[0]
    for (item in items) if (item > best) best = item
    return best
}

fun main() {
    println(largest(listOf(3, 9, 4)))
    println(largest(listOf("pear", "apple", "plum")))
}
```

```output
9
plum
```

## Variance: in and out

A `List<String>` can be used where a `List<Any>` is expected, because `List` is declared `List<out E>`: it only **produces** `E`s. A `MutableList<String>` cannot, since you could add an `Int` to it through the `MutableList<Any>` view.

![out types can be read as a supertype; in types can accept a subtype](images/variance.svg)

```kotlin run
interface Source<out T> {             // only returns T
    fun next(): T
}

interface Sink<in T> {                // only accepts T
    fun put(item: T)
}

class Counter : Source<Int> {
    private var n = 0
    override fun next() = ++n
}

class Printer : Sink<Any> {
    override fun put(item: Any) = println("got $item")
}

fun main() {
    val numbers: Source<Number> = Counter()   // OK: out
    println(numbers.next())
    val strings: Sink<String> = Printer()     // OK: in
    strings.put("hello")
}
```

```output
1
got hello
```

## Reified type parameters

Normally type arguments are erased at run time. In an `inline` function, `reified` keeps them, so you can check `is T`:

```kotlin run
inline fun <reified T> List<Any>.only(): List<T> = filter { it is T }.map { it as T }

fun main() {
    val mixed: List<Any> = listOf(1, "two", 3, "four", 5.0)
    println(mixed.only<String>())
    println(mixed.only<Int>().sum())
    println(mixed.filterIsInstance<Double>())   // the standard library version
}
```

```output
[two, four]
4
[5.0]
```

```quiz
? What does <T : Comparable<T>> mean?
* T must be a type that can be compared with itself
- T is optional
- T must be a number

? Why can a List<String> be used as a List<Any>?
* List is covariant (out): it only produces elements
- Kotlin ignores generic types
- Because String has no subclasses

? What does reified allow?
* Using the type parameter at run time, for example in an is-check
- Making T nullable
- Calling the function without arguments
```

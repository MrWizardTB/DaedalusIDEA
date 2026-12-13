# Data, Enum and Sealed Classes

## Data classes

A `data class` is a class for holding data. The compiler generates `toString`, `equals`/`hashCode` (value equality), `copy` and destructuring for the properties in the primary constructor.

```kotlin run
data class Point(val x: Int, val y: Int)

fun main() {
    val a = Point(3, 4)
    val b = Point(3, 4)
    val c = a.copy(y = 10)

    println(a)
    println(a == b)          // same data: equal
    println(a === b)         // different objects
    println(c)
    val (x, y) = c
    println(x + y)
    println(setOf(a, b, c).size)
}
```

```output
Point(x=3, y=4)
true
false
Point(x=3, y=10)
13
2
```

`==` compares values (calls `equals`); `===` checks whether two references point to the same object.

![A data class compares by value; copy changes one field](images/data-class.svg)

## Enum classes

```kotlin run
enum class Day(val weekend: Boolean = false) {
    MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY,
    SATURDAY(true), SUNDAY(true);

    fun next(): Day = entries[(ordinal + 1) % entries.size]
}

fun main() {
    val today = Day.SATURDAY
    println(today)
    println(today.ordinal)
    println(today.weekend)
    println(today.next())
    println(Day.SUNDAY.next())
    println(Day.valueOf("MONDAY") < Day.FRIDAY)
    println(Day.entries.filter { it.weekend })
}
```

```output
SATURDAY
5
true
SUNDAY
MONDAY
true
[SATURDAY, SUNDAY]
```

## Sealed classes

A `sealed` class or interface has a **fixed set of subclasses**, all known to the compiler. A `when` over it needs no `else`, and adding a new subclass makes every incomplete `when` a compile error:

```kotlin run
sealed interface Shape
data class Circle(val radius: Double) : Shape
data class Rect(val width: Double, val height: Double) : Shape
data object Empty : Shape

fun area(s: Shape): Double = when (s) {
    is Circle -> 3.0 * s.radius * s.radius     // 3.0 keeps the output short
    is Rect -> s.width * s.height
    Empty -> 0.0
}

fun main() {
    val shapes = listOf(Circle(1.0), Rect(2.0, 3.0), Empty)
    for (s in shapes) println("$s: ${area(s)}")
}
```

```output
Circle(radius=1.0): 3.0
Rect(width=2.0, height=3.0): 6.0
Empty: 0.0
```

Sealed types model states and results cleanly:

```kotlin run
sealed interface LoadState {
    data object Loading : LoadState
    data class Ready(val items: List<String>) : LoadState
    data class Failed(val reason: String) : LoadState
}

fun render(state: LoadState): String = when (state) {
    LoadState.Loading -> "spinner"
    is LoadState.Ready -> "${state.items.size} items"
    is LoadState.Failed -> "error: ${state.reason}"
}

fun main() {
    println(render(LoadState.Loading))
    println(render(LoadState.Ready(listOf("a", "b"))))
    println(render(LoadState.Failed("offline")))
}
```

```output
spinner
2 items
error: offline
```

```quiz
? What does copy(y = 10) do on a data class?
* Creates a new object with y changed and the other properties the same
- Changes y in place
- Copies only y

? What is the difference between == and ===?
* == compares values; === compares references
- They are the same
- === compares types

? Why does a when over a sealed type not need else?
* The compiler knows every possible subclass
- Sealed types cannot be null
- when never needs else
```

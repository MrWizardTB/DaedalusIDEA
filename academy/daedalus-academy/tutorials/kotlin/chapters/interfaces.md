# Inheritance and Interfaces

Kotlin classes are **final** by default: you cannot inherit from them unless they are marked `open` (or `abstract`). The same goes for members, which must be `open` to be overridden.

```kotlin run
abstract class Animal(val name: String) {
    abstract fun sound(): String
    open fun describe() = "$name says ${sound()}"
}

class Dog(name: String) : Animal(name) {
    override fun sound() = "woof"
}

class Cat(name: String) : Animal(name) {
    override fun sound() = "meow"
    override fun describe() = super.describe() + " (and ignores you)"
}

fun main() {
    val pets: List<Animal> = listOf(Dog("Rex"), Cat("Tom"))
    for (p in pets) println(p.describe())
}
```

```output
Rex says woof
Tom says meow (and ignores you)
```

`: Animal(name)` both inherits and calls the base class constructor.

![open classes can be extended; interfaces add capabilities](images/inheritance.svg)

## Interfaces

An **interface** declares what a type can do. It may contain default implementations, but no state. A class can implement many interfaces:

```kotlin run
interface Playable {
    val title: String
    fun play() = println("playing $title")
}

interface Skippable {
    fun skip() = println("skipped")
}

class Song(override val title: String, private val seconds: Int) : Playable, Skippable {
    override fun play() = println("♪ $title (${seconds / 60}:${(seconds % 60).toString().padStart(2, '0')})")
}

class Podcast(name: String, episode: Int) : Playable {
    override val title = "$name #$episode"
}

fun main() {
    val queue: List<Playable> = listOf(Song("Labyrinth", 214), Podcast("Daedalus Talks", 3))
    queue.forEach { it.play() }
    val first = queue.first()
    if (first is Skippable) first.skip()
}
```

```output
♪ Labyrinth (3:34)
playing Daedalus Talks #3
skipped
```

## Delegation

`by` implements an interface by forwarding to another object, a simple way to prefer composition over inheritance:

```kotlin run
interface Logger {
    fun log(msg: String)
}

class ConsoleLogger : Logger {
    override fun log(msg: String) = println("[log] $msg")
}

class Service(logger: Logger) : Logger by logger {
    fun work() {
        log("working")
        log("done")
    }
}

fun main() {
    Service(ConsoleLogger()).work()
}
```

```output
[log] working
[log] done
```

## Checking and casting types

```kotlin run
fun main() {
    val things: List<Any> = listOf(42, "maze", 3.5, 'c')
    for (t in things) {
        val text = when (t) {
            is Int -> "Int ${t + 1}"
            is String -> "String ${t.uppercase()}"
            else -> "other ${t::class.simpleName}"
        }
        println(text)
    }
    val s: String? = things[1] as? String      // safe cast: null if wrong type
    val n: Int? = things[1] as? Int
    println("$s $n")
}
```

```output
Int 43
String MAZE
other Double
other Char
maze null
```

```quiz
? Can you inherit from a Kotlin class by default?
* No, classes are final unless marked open or abstract
- Yes, always
- Only from data classes

? What does `as?` do?
* Casts, giving null if the value has a different type
- Casts and throws if it fails
- Checks equality

? What does `Logger by logger` do?
* Implements Logger by forwarding its calls to logger
- Creates a subclass of logger
- Copies logger
```

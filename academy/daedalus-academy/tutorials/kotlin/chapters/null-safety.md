# Null Safety

In Kotlin, a normal type **cannot** hold `null`. To allow it, add `?` to the type. The compiler then makes you handle the `null` case before using the value, which removes most `NullPointerException`s.

```kotlin run
fun main() {
    val name: String = "Ada"
    // val bad: String = null          // compile error
    val nickname: String? = null       // allowed

    println(name.length)
    // println(nickname.length)        // compile error: nickname might be null
    println(nickname?.length)          // safe call: null instead of a crash
    println(nickname ?: "(none)")      // Elvis operator: a default
    println(nickname?.length ?: 0)
}
```

```output
3
null
(none)
0
```

![?. passes null along; ?: replaces it with a default](images/null.svg)

## Checking for null

After an `if (x != null)` check, the compiler smart-casts `x` to the non-null type:

```kotlin run
fun describe(text: String?): String {
    if (text == null) return "nothing"
    return "${text.length} characters"     // text is a String here
}

fun main() {
    println(describe(null))
    println(describe("labyrinth"))
}
```

```output
nothing
9 characters
```

## let and the Elvis operator

`?.let { }` runs a block only when the value is not null. `?:` can also `return` or `throw`:

```kotlin run
fun parsePort(text: String?): Int {
    val port = text?.toIntOrNull() ?: return 8080
    require(port in 1..65535) { "port out of range: $port" }
    return port
}

fun main() {
    val email: String? = "ada@example.com"
    email?.let { println("sending to $it") }

    val missing: String? = null
    missing?.let { println("never printed") }

    println(parsePort("3000"))
    println(parsePort(null))
    println(parsePort("abc"))
}
```

```output
sending to ada@example.com
3000
8080
8080
```

## Not-null assertion and collections

`!!` says "I am sure this is not null" and throws if you are wrong. Use it rarely.

```kotlin run
fun main() {
    val values: List<String?> = listOf("3", null, "x", "5")
    val numbers = values.mapNotNull { it?.toIntOrNull() }
    println(numbers)
    println(numbers.sum())

    val maybe: String? = null
    try {
        println(maybe!!.length)
    } catch (e: NullPointerException) {
        println("!! threw NullPointerException")
    }
}
```

```output
[3, 5]
8
!! threw NullPointerException
```

```quiz
? What does String? mean?
* A String that may be null
- An optional function parameter
- A string of unknown length

? What does a ?: b give when a is null?
* b
- null
- An exception

? What does `!!` do when the value is null?
* Throws a NullPointerException
- Returns an empty value
- Nothing
```

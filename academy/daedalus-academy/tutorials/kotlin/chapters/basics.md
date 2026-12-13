# Variables and Types

Kotlin has two kinds of variables:

- `val` is **read-only**: assigned once.
- `var` is **mutable**: can be reassigned.

```kotlin run
fun main() {
    val language = "Kotlin"      // type inferred: String
    var version = 1
    version = 2                  // fine: var
    // language = "Java"         // error: val cannot be reassigned

    val pi: Double = 3.14159     // explicit type
    println("$language $version $pi")
}
```

```output
Kotlin 2 3.14159
```

Prefer `val`; use `var` only when the value really changes. Code with fewer mutable variables is easier to follow.

## Basic types

| Type | Example | Notes |
|---|---|---|
| `Int` | `42` | 32-bit whole number |
| `Long` | `8_100_000_000L` | 64-bit |
| `Double` | `9.5` | 64-bit floating point |
| `Boolean` | `true` | |
| `Char` | `'A'` | one character |
| `String` | `"maze"` | text |

```kotlin run
fun main() {
    val big = 8_100_000_000L
    val ratio = 3 / 4            // Int division
    val exact = 3.0 / 4
    val letter = 'A'

    println(big)
    println(ratio)
    println(exact)
    println(letter + 2)          // Char arithmetic
    println(Int.MAX_VALUE)
    println(Int.MAX_VALUE + 1)   // overflows and wraps around
}
```

```output
8100000000
0
0.75
C
2147483647
-2147483648
```

## Conversions

Kotlin never converts number types silently. Convert explicitly:

```kotlin run
fun main() {
    val count: Int = 7
    val asDouble: Double = count.toDouble()
    val truncated = 7.9.toInt()
    val parsed = "42".toInt()
    val maybe = "forty".toIntOrNull()   // null instead of an exception

    println(asDouble / 2)
    println(truncated)
    println(parsed + 1)
    println(maybe)
}
```

```output
3.5
7
43
null
```

## Everything is an object

There are no primitive types in the language: you can call methods on numbers and characters. The compiler still uses fast primitives under the hood.

```kotlin run
fun main() {
    println(255.toString(16))
    println((-7).absoluteValue())
    println('k'.uppercaseChar())
    println(10.coerceIn(1, 5))
}

fun Int.absoluteValue(): Int = if (this < 0) -this else this
```

```output
ff
7
K
5
```

`absoluteValue` here is an **extension function**, a Kotlin feature you will meet later.

```quiz
? What is the difference between val and var?
* val cannot be reassigned; var can
- val is for numbers, var for text
- There is none

? What is 7 / 2 in Kotlin when both are Int?
* 3
- 3.5
- 4

? What does "forty".toIntOrNull() return?
* null
- 0
- It throws an exception
```

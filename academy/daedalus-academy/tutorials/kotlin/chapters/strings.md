# Strings and Templates

A **string template** puts values into text: `$name` for a variable, `${expression}` for anything more:

```kotlin run
fun main() {
    val item = "tea"
    val qty = 3
    val price = 250   // cents
    println("$qty x $item = ${qty * price / 100}.${qty * price % 100} EUR")
    println("${item.uppercase()} has ${item.length} letters")
    println("A literal dollar: \$5")
}
```

```output
3 x tea = 7.50 EUR
TEA has 3 letters
A literal dollar: $5
```

## Common operations

Strings are immutable; every operation returns a new string.

```kotlin run
fun main() {
    val s = "  Labyrinth Tile  "
    val t = s.trim()

    println("[$t]")
    println(t.length)
    println(t.lowercase())
    println(t.contains("Tile"))
    println(t.replace("Tile", "Mark"))
    println(t.substring(0, 9))
    println(t.first())
    println(t.split(" "))
    println(t.reversed())
}
```

```output
[Labyrinth Tile]
14
labyrinth tile
true
Labyrinth Mark
Labyrinth
L
[Labyrinth, Tile]
eliT htnirybaL
```

Note that `Boolean` values print as lowercase `true` and `false`.

## Comparing

`==` compares content (it calls `equals`), unlike Java where `==` on strings compares references:

```kotlin run
fun main() {
    val a = "maze"
    val b = StringBuilder("ma").append("ze").toString()
    println(a == b)
    println(a.equals("MAZE", ignoreCase = true))
    println("apple" < "banana")
    println("Zebra".compareTo("apple") < 0)
}
```

```output
true
true
true
true
```

Uppercase letters sort before lowercase ones in plain string comparison.

## Multi-line strings

Triple-quoted strings keep line breaks and need no escaping. `trimIndent()` removes the common indentation:

```kotlin run
fun main() {
    val poem = """
        Through the maze
        the thread runs back
        to the door.
    """.trimIndent()
    println(poem)
    println(poem.lines().size)
}
```

```output
Through the maze
the thread runs back
to the door.
3
```

## Building strings

```kotlin run
fun main() {
    val squares = buildString {
        for (i in 1..5) {
            append(i * i)
            if (i < 5) append(", ")
        }
    }
    println(squares)
    println((1..5).joinToString(" | ") { "#$it" })
    println("ab".repeat(3))
    println("7".padStart(3, '0'))
}
```

```output
1, 4, 9, 16, 25
#1 | #2 | #3 | #4 | #5
ababab
007
```

![${…} evaluates an expression inside the string](images/template.svg)

```quiz
? How do you put an expression like a + b into a string?
* "${a + b}"
- "$a + b"
- "{a + b}"

? What does == do with two strings in Kotlin?
* Compares their content
- Compares whether they are the same object
- Concatenates them

? What does trimIndent() do?
* Removes the common leading indentation of a multi-line string
- Removes all spaces
- Trims only the first line
```

# Lambdas and Collection Operations

A **lambda** is a function written as a value, in braces: `{ x: Int -> x * 2 }`. If it has a single parameter, you can omit it and use `it`. When the last argument of a call is a lambda, it goes **outside** the parentheses.

```kotlin run
fun main() {
    val double = { x: Int -> x * 2 }
    val greet: (String) -> String = { "Hello, $it!" }

    println(double(21))
    println(greet("Ada"))

    val numbers = listOf(5, 3, 8, 1, 9, 2, 7)
    println(numbers.filter { it % 2 == 0 })
    println(numbers.map { it * it })
    println(numbers.sorted())
    println(numbers.sum())
    println(numbers.count { it > 4 })
}
```

```output
42
Hello, Ada!
[8, 2]
[25, 9, 64, 1, 81, 4, 49]
[1, 2, 3, 5, 7, 8, 9]
35
4
```

![filter keeps, map transforms: a pipeline of steps](images/pipeline-ops.svg)

## Working with objects

```kotlin run
data class Book(val title: String, val author: String, val year: Int, val pages: Int)

fun main() {
    val books = listOf(
        Book("Dune", "Herbert", 1965, 412),
        Book("Emma", "Austen", 1815, 474),
        Book("Persuasion", "Austen", 1817, 249),
        Book("Neuromancer", "Gibson", 1984, 271),
    )

    println(books.filter { it.year > 1900 }.sortedBy { it.title }.map { it.title })
    println(books.groupBy { it.author }.mapValues { (_, list) -> list.size })
    println(books.sumOf { it.pages })
    println(books.maxBy { it.pages }.title)
    println(books.any { it.pages > 450 })
    println(books.all { it.year > 1800 })
    println(books.first { it.author == "Austen" }.title)
    println(books.find { it.author == "Tolkien" })
    val (old, new) = books.partition { it.year < 1900 }
    println("${old.size} old, ${new.size} new")
}
```

```output
[Dune, Neuromancer]
{Herbert=1, Austen=2, Gibson=1}
1406
Emma
true
true
Emma
null
2 old, 2 new
```

## Useful operations

| Operation | Does |
|---|---|
| `filter`, `filterNot` | keep / drop items matching a condition |
| `map`, `mapNotNull`, `flatMap` | transform items |
| `sortedBy`, `sortedByDescending`, `sortedWith` | sort |
| `groupBy`, `associateBy`, `partition` | split or index |
| `first`, `firstOrNull`, `find`, `single` | one item |
| `any`, `all`, `none`, `count` | ask questions |
| `sumOf`, `maxBy`, `minBy`, `average` | aggregate |
| `take`, `drop`, `chunked`, `windowed`, `zip`, `distinct` | reshape |
| `fold`, `reduce` | combine everything into one value |

```kotlin run
fun main() {
    val words = listOf("maze", "thread", "minotaur", "wing", "labyrinth", "maze")
    println(words.distinct())
    println(words.take(2))
    println(words.chunked(4))
    println(words.zip(listOf(1, 2, 3)))
    println(words.fold(0) { total, w -> total + w.length })
    println(listOf(1, 2, 3, 4).windowed(2) { it.sum() })
    println(listOf(listOf(1, 2), listOf(3)).flatten())
}
```

```output
[maze, thread, minotaur, wing, labyrinth]
[maze, thread]
[[maze, thread, minotaur, wing], [labyrinth, maze]]
[(maze, 1), (thread, 2), (minotaur, 3)]
35
[3, 5, 7]
[1, 2, 3]
```

## Sequences

Each list operation builds a new list. For long chains on big data, a **sequence** processes items one at a time and stops early:

```kotlin run
fun main() {
    val firstBigSquare = generateSequence(1) { it + 1 }
        .map { it * it }
        .first { it > 500 }
    println(firstBigSquare)

    var checked = 0
    val result = (1..1_000_000).asSequence()
        .filter { checked++; it % 7 == 0 }
        .take(3)
        .toList()
    println("$result after checking $checked numbers")
}
```

```output
529
[7, 14, 21] after checking 21 numbers
```

## Functions that take functions

```kotlin run
fun applyTwice(x: Int, f: (Int) -> Int): Int = f(f(x))

fun makeCounter(): () -> Int {
    var count = 0
    return { ++count }
}

fun main() {
    println(applyTwice(3) { it * 10 })
    println(applyTwice(3, ::square))       // a reference to a named function
    val next = makeCounter()
    next()
    println(next())
}

fun square(x: Int) = x * x
```

```output
300
81
2
```

```quiz
? What is `it` in a lambda?
* The implicit name of a lambda's single parameter
- The return value
- The collection being processed

? What does fold(0) { total, w -> total + w.length } compute?
* The sum of all word lengths
- The number of words
- The longest word

? Why use a sequence?
* It processes items lazily, one at a time, and can stop early
- It sorts automatically
- It uses less code
```

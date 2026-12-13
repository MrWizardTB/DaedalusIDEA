# Collections

Kotlin distinguishes **read-only** collections (`List`, `Set`, `Map`) from **mutable** ones (`MutableList`, `MutableSet`, `MutableMap`).

```kotlin run
fun main() {
    val fruits = listOf("apple", "banana", "cherry")      // read-only
    val basket = mutableListOf("apple")                   // mutable
    basket.add("pear")
    basket += "plum"
    basket.remove("apple")

    println(fruits)
    println(fruits[1])
    println(fruits.size)
    println(basket)
    println("cherry" in fruits)
    println(fruits.indexOf("cherry"))
    println(fruits.last())
}
```

```output
[apple, banana, cherry]
banana
3
[pear, plum]
true
2
cherry
```

Read-only does not mean immutable: it means *this reference* offers no methods to change the list. Prefer read-only types in function signatures.

## Sets and maps

```kotlin run
fun main() {
    val colours = setOf("red", "green", "red", "blue")
    println(colours)
    println(colours.size)

    val stock = mutableMapOf("tea" to 4, "jam" to 0)
    stock["honey"] = 7
    stock["tea"] = stock.getValue("tea") + 2

    println(stock)
    println(stock["tea"])
    println(stock["bread"])                  // missing key: null
    println(stock.getOrDefault("bread", -1))
    for ((item, qty) in stock) {
        println("$item: $qty")
    }
}
```

```output
[red, green, blue]
3
{tea=6, jam=0, honey=7}
6
null
-1
tea: 6
jam: 0
honey: 7
```

`setOf` and `mapOf` keep insertion order when printed.

![Read-only and mutable collection interfaces](images/collections.svg)

## Arrays

`Array<T>` and the primitive arrays (`IntArray`, `DoubleArray`) have a fixed size. Use them for performance or Java interop; lists are more convenient otherwise.

```kotlin run
fun main() {
    val squares = IntArray(5) { it * it }
    println(squares.joinToString())
    println(squares.sum())
    squares[0] = 100
    println(squares.contentToString())
    val grid = Array(2) { row -> IntArray(3) { col -> row * 3 + col } }
    println(grid.joinToString(" / ") { it.joinToString(",") })
}
```

```output
0, 1, 4, 9, 16
30
[100, 1, 4, 9, 16]
0,1,2 / 3,4,5
```

Printing an array directly shows only its type and address; use `contentToString()` or `joinToString()`.

## Building collections

```kotlin run
fun main() {
    val evens = List(5) { it * 2 }
    val squares = (1..4).associateWith { it * it }
    val letters = buildList {
        add('a')
        addAll(listOf('b', 'c'))
    }
    println(evens)
    println(squares)
    println(letters)
    println(listOf(3, 1, 2).sorted() + listOf(9))
}
```

```output
[0, 2, 4, 6, 8]
{1=1, 2=4, 3=9, 4=16}
[a, b, c]
[1, 2, 3, 9]
```

```quiz
? What is the difference between listOf and mutableListOf?
* listOf gives a read-only list; mutableListOf one you can change
- listOf is faster but holds only numbers
- There is none

? What does map["missing"] return?
* null
- 0
- It throws an exception

? How do you print the contents of an IntArray?
* contentToString() or joinToString()
- println(array) shows the contents
- array.print()
```

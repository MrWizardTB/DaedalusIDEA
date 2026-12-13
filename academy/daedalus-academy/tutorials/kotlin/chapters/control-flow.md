# if, when and Loops

## if is an expression

In Kotlin, `if` returns a value, so there is no separate `? :` operator:

```kotlin run
fun main() {
    val temperature = 23
    val clothing = if (temperature >= 20) "t-shirt" else "jumper"
    println(clothing)

    if (temperature > 30) {
        println("hot")
    } else if (temperature > 15) {
        println("mild")
    } else {
        println("cold")
    }
}
```

```output
t-shirt
mild
```

## when

`when` replaces `switch` and is far more flexible: it matches values, ranges, types or arbitrary conditions, and also returns a value.

```kotlin run
fun grade(score: Int): String = when {
    score >= 90 -> "excellent"
    score >= 70 -> "good"
    score >= 50 -> "pass"
    else -> "fail"
}

fun describe(x: Any): String = when (x) {
    0 -> "zero"
    is Int -> if (x in 1..9) "a digit" else "a number"     // smart cast to Int
    is String -> "text of length ${x.length}"
    is List<*> -> "a list of ${x.size}"
    else -> "something else"
}

fun main() {
    for (s in listOf(95, 72, 50, 10)) println("$s: ${grade(s)}")
    println(describe(0))
    println(describe(7))
    println(describe("maze"))
    println(describe(listOf(1, 2, 3)))
    println(describe(3.5))
}
```

```output
95: excellent
72: good
50: pass
10: fail
zero
a digit
text of length 4
a list of 3
something else
```

![when checks each branch in order and takes the first match](images/when.svg)

After `is String ->`, Kotlin knows `x` is a `String` in that branch: a **smart cast**.

## Ranges and for

```kotlin run
fun main() {
    for (i in 1..5) print("$i ")          // 1 to 5 inclusive
    println()
    for (i in 0 until 5 step 2) print("$i ")
    println()
    for (i in 10 downTo 0 step 3) print("$i ")
    println()
    for ((index, c) in "maze".withIndex()) print("$index$c ")
    println()
    println(7 in 1..10)
}
```

```output
1 2 3 4 5 
0 2 4 
10 7 4 1 
0m 1a 2z 3e 
true
```

## while, break and continue

```kotlin run
fun main() {
    var n = 1
    while (n < 100) n *= 3
    println(n)

    var found = -1
    outer@ for (row in 0 until 4) {
        for (col in 0 until 4) {
            if (row * col == 6) {
                found = row * 10 + col
                break@outer          // leave both loops
            }
        }
    }
    println(found)

    repeat(3) { print("hip ") }
    println("hooray")
}
```

```output
243
23
hip hip hip hooray
```

A **label** such as `outer@` lets `break` or `continue` act on an outer loop.

```quiz
? What does `if` return in Kotlin?
* The value of the branch that runs, so it can be assigned
- Nothing; it is only a statement
- Always a Boolean

? What does 0 until 5 contain?
* 0, 1, 2, 3, 4
- 0, 1, 2, 3, 4, 5
- 1, 2, 3, 4, 5

? What is a smart cast?
* After an is-check, the compiler treats the value as that type
- Converting a Double to an Int
- A cast that never fails
```

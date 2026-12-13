# Functions

Functions are declared with `fun`. Parameter types are required; the return type follows a colon.

```kotlin run
fun add(a: Int, b: Int): Int {
    return a + b
}

fun square(x: Int) = x * x            // single-expression function: type inferred

fun greet(name: String, greeting: String = "Hello") {   // default argument
    println("$greeting, $name!")
}

fun main() {
    println(add(2, 3))
    println(square(9))
    greet("Ada")
    greet("Alan", "Welcome")
    greet(greeting = "Hi", name = "Grace")              // named arguments
}
```

```output
5
81
Hello, Ada!
Welcome, Alan!
Hi, Grace!
```

A function without a useful result returns `Unit` (Kotlin's `void`), which you do not need to write.

## Variable arguments and multiple results

```kotlin run
fun sum(vararg numbers: Int): Int = numbers.sum()

fun minMax(values: List<Int>): Pair<Int, Int> = Pair(values.min(), values.max())

fun main() {
    println(sum())
    println(sum(1, 2, 3, 4))
    val (lo, hi) = minMax(listOf(8, 3, 12, 5))   // destructuring
    println("$lo..$hi")
    println(minMax(listOf(4, 9)))
}
```

```output
0
10
3..12
(4, 9)
```

`Pair` (and `Triple`) bundle values; for anything with meaning, a small data class is clearer.

## Local and recursive functions

```kotlin run
fun factorial(n: Int): Long = if (n <= 1) 1 else n * factorial(n - 1)

tailrec fun gcd(a: Int, b: Int): Int = if (b == 0) a else gcd(b, a % b)

fun main() {
    fun shout(s: String) = s.uppercase() + "!"   // a local function
    println(factorial(20))
    println(gcd(84, 36))
    println(shout("maze"))
}
```

```output
2432902008176640000
12
MAZE!
```

`tailrec` turns a recursive call in tail position into a loop, so it cannot overflow the stack.

## Infix and operator functions

```kotlin run
infix fun Int.times(s: String) = s.repeat(this)

data class Vec(val x: Int, val y: Int) {
    operator fun plus(o: Vec) = Vec(x + o.x, y + o.y)
}

fun main() {
    println(3 times "ab")
    println(Vec(1, 2) + Vec(3, 4))
    val pair = "key" to 42            // `to` is an infix function that makes a Pair
    println(pair)
}
```

```output
ababab
Vec(x=4, y=6)
(key, 42)
```

![Calling a function with positional, default and named arguments](images/arguments.svg)

```quiz
? What does `fun square(x: Int) = x * x` declare?
* A single-expression function whose return type is inferred
- A variable called square
- A lambda that is never called

? What is the return type of a function that returns nothing useful?
- void
* Unit
- Nothing

? What does "key" to 42 create?
* A Pair("key", 42)
- A map with one entry
- A range from "key" to 42
```

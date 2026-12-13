# Exceptions and Result

Kotlin uses exceptions like Java, with one difference: there are **no checked exceptions**, so the compiler never forces you to catch or declare them.

```kotlin run
fun main() {
    val numbers = listOf(1, 2, 3)
    try {
        println(numbers[5])
    } catch (e: IndexOutOfBoundsException) {
        println("no element at index 5")
    } finally {
        println("finally always runs")
    }

    val parsed = try {
        "forty".toInt()
    } catch (e: NumberFormatException) {
        -1
    }
    println(parsed)
}
```

```output
no element at index 5
finally always runs
-1
```

`try` is an **expression**: its value is the last expression of the `try` or `catch` block that ran.

## Throwing, require and check

```kotlin run
fun withdraw(balance: Int, amount: Int): Int {
    require(amount > 0) { "amount must be positive, was $amount" }      // bad argument
    check(balance >= 0) { "balance is corrupt" }                         // bad state
    if (amount > balance) throw IllegalStateException("insufficient funds")
    return balance - amount
}

fun main() {
    println(withdraw(100, 30))
    for (amount in listOf(-5, 500)) {
        try {
            withdraw(100, amount)
        } catch (e: IllegalArgumentException) {
            println("argument: ${e.message}")
        } catch (e: IllegalStateException) {
            println("state: ${e.message}")
        }
    }
}
```

```output
70
argument: amount must be positive, was -5
state: insufficient funds
```

| Function | Throws | Use for |
|---|---|---|
| `require(cond)` | `IllegalArgumentException` | checking arguments |
| `check(cond)` | `IllegalStateException` | checking an object's state |
| `error("msg")` | `IllegalStateException` | code that should be unreachable |
| `requireNotNull(x)` | `IllegalArgumentException` | a value that must not be null |

![Exceptions travel up the call stack; Result carries success or failure as a value](images/errors.svg)

## Result and runCatching

`runCatching` turns an exception into a value of type `Result<T>`, which you can transform and inspect without `try`:

```kotlin run
fun parseAge(text: String): Result<Int> = runCatching {
    val n = text.trim().toInt()
    require(n in 0..150) { "unrealistic age $n" }
    n
}

fun main() {
    for (input in listOf("36", "abc", "200")) {
        val r = parseAge(input)
        val text = r.fold(
            onSuccess = { "ok: $it" },
            onFailure = { "failed: ${it::class.simpleName}" },
        )
        println("$input -> $text")
    }
    println(parseAge("41").map { it + 1 }.getOrNull())
    println(parseAge("x").getOrDefault(0))
}
```

```output
36 -> ok: 36
abc -> failed: NumberFormatException
200 -> failed: IllegalArgumentException
42
0
```

## use: closing resources

`use` closes a resource after the block, even when an exception is thrown (like Java's try-with-resources):

```kotlin run
class Connection(private val name: String) : AutoCloseable {
    init { println("open $name") }
    fun query() = "3 rows"
    override fun close() = println("close $name")
}

fun main() {
    val result = Connection("db").use { it.query() }
    println(result)
}
```

```output
open db
close db
3 rows
```

```quiz
? Does Kotlin have checked exceptions?
- Yes, like Java
* No, the compiler never forces you to catch exceptions
- Only for I/O

? Which function checks a function argument and throws IllegalArgumentException?
* require
- check
- assert

? What does runCatching return?
* A Result holding either the value or the exception
- The value or null
- Nothing; it rethrows
```

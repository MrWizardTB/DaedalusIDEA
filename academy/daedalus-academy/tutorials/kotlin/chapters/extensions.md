# Extensions and Scope Functions

## Extension functions

An **extension** adds a function to an existing type without changing or inheriting from it. Inside, `this` is the receiver:

```kotlin run
fun String.isPalindrome(): Boolean {
    val clean = this.lowercase().filter { it.isLetter() }
    return clean == clean.reversed()
}

fun Int.isEven() = this % 2 == 0

val String.initials: String                     // an extension property
    get() = split(" ").joinToString("") { it.first().uppercase() }

fun main() {
    println("Never odd or even".isPalindrome())
    println("labyrinth".isPalindrome())
    println(10.isEven())
    println("ada king lovelace".initials)
}
```

```output
true
false
true
AKL
```

Extensions are resolved at compile time from the variable's declared type; they cannot access private members. Much of Kotlin's standard library (`filter`, `map`, `joinToString`) is written as extensions.

## Scope functions

Five functions run a block of code on an object. They differ in how the block sees the object (`it` or `this`) and what they return:

| Function | Object is | Returns | Typical use |
|---|---|---|---|
| `let` | `it` | the block's result | work with a non-null value: `x?.let { … }` |
| `apply` | `this` | the object | configure an object |
| `also` | `it` | the object | side effects such as logging |
| `run` | `this` | the block's result | compute something from an object |
| `with(obj)` | `this` | the block's result | several calls on one object |

![apply and also return the object; let and run return the block's result](images/scope.svg)

```kotlin run
class Request {
    var url = ""
    var method = "GET"
    val headers = mutableMapOf<String, String>()
    override fun toString() = "$method $url $headers"
}

fun main() {
    val request = Request().apply {          // configure, get the object back
        url = "/api/users"
        method = "POST"
        headers["Accept"] = "json"
    }.also { println("built: $it") }         // log, still get the object

    val length = request.url.let { it.length }
    val summary = request.run { "$method to $url" }
    val headerCount = with(request.headers) { size }

    println(length)
    println(summary)
    println(headerCount)
}
```

```output
built: POST /api/users {Accept=json}
10
POST to /api/users
1
```

## takeIf and other small helpers

```kotlin run
fun main() {
    val input = "  42  "
    val number = input.trim().toIntOrNull()?.takeIf { it > 0 }
    println(number)

    val negative = "-5".toIntOrNull()?.takeIf { it > 0 } ?: 1
    println(negative)

    val names = listOf("Ada", "Alan")
    println(names.ifEmpty { listOf("nobody") })
    println(emptyList<String>().ifEmpty { listOf("nobody") })
}
```

```output
42
1
[Ada, Alan]
[nobody]
```

```quiz
? What does an extension function do?
* Adds a function to an existing type without modifying it
- Creates a subclass
- Changes the original class's source code

? Which scope function returns the object itself and uses `this`?
* apply
- let
- run

? What does x.takeIf { cond } return when cond is false?
* null
- x
- false
```

# Classes and Properties

Kotlin declares the **primary constructor** in the class header. Parameters marked `val` or `var` become properties directly:

```kotlin run
class BankAccount(val owner: String, initial: Int = 0) {
    var balance: Int = initial
        private set                    // readable everywhere, set only inside

    fun deposit(amount: Int) {
        require(amount > 0) { "amount must be positive" }
        balance += amount
    }

    fun withdraw(amount: Int): Boolean {
        if (amount > balance) return false
        balance -= amount
        return true
    }

    override fun toString() = "Account of $owner ($balance)"
}

fun main() {
    val account = BankAccount("Ada")     // no `new` keyword
    account.deposit(100)
    println(account.withdraw(30))
    println(account.withdraw(500))
    println(account.balance)
    println(account)
}
```

```output
true
false
70
Account of Ada (70)
```

![The class header declares the constructor and the properties](images/class.svg)

## Properties with getters and setters

A property can compute its value or validate assignments. Inside a setter, `field` is the stored value:

```kotlin run
class Temperature(celsius: Double) {
    var celsius: Double = celsius
        set(value) {
            field = if (value < -273.15) -273.15 else value
        }

    val fahrenheit: Double
        get() = celsius * 9 / 5 + 32
}

fun main() {
    val t = Temperature(25.0)
    println(t.fahrenheit)
    t.celsius = -300.0
    println(t.celsius)
}
```

```output
77.0
-273.15
```

## init blocks and secondary constructors

```kotlin run
class Rectangle(val width: Int, val height: Int) {
    val area = width * height

    init {
        require(width > 0 && height > 0) { "sides must be positive" }
        println("created ${width}x$height")
    }

    constructor(side: Int) : this(side, side)   // a square
}

fun main() {
    println(Rectangle(2, 3).area)
    println(Rectangle(4).area)
    try {
        Rectangle(0, 5)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
created 2x3
6
created 4x4
16
sides must be positive
```

## Visibility, objects and companions

Members are `public` by default; `private`, `protected` and `internal` (same module) restrict them. An `object` is a single instance; a `companion object` holds members shared by the whole class, like Java's `static`:

```kotlin run
object Config {
    val appName = "Daedalus"
    var debug = false
}

class Ticket private constructor(val number: Int) {
    companion object {
        private var issued = 0
        fun next(): Ticket = Ticket(++issued)
    }
}

fun main() {
    Config.debug = true
    println("${Config.appName} debug=${Config.debug}")
    val a = Ticket.next()
    val b = Ticket.next()
    println("${a.number} ${b.number}")
}
```

```output
Daedalus debug=true
1 2
```

```quiz
? How do you create an instance of class Point?
* Point(1, 2)
- new Point(1, 2)
- Point.new(1, 2)

? What does `private set` on a property do?
* Only the class can change it; everyone can read it
- Nobody can read it
- It makes the property constant

? What is a companion object for?
* Members that belong to the class itself rather than to each instance
- Creating a copy of an object
- Private helper classes
```

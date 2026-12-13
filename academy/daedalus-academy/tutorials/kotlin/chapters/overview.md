# Kotlin Overview

**Kotlin** is a modern, statically typed language from JetBrains, first released in 2016. It runs on the Java Virtual Machine (JVM) and works with all existing Java libraries, and it can also compile to JavaScript, WebAssembly and native code. Google made it the preferred language for Android in 2019; it is also widely used for server back ends (Spring, Ktor) and multiplatform apps.

![kotlinc compiles to JVM bytecode that runs next to Java code](images/pipeline.svg)

## Hello, world

```kotlin run
fun main() {
    println("Hello, world!")
    val name = "Ada"
    val year = 1843
    println("$name published her notes in $year.")
}
```

```output
Hello, world!
Ada published her notes in 1843.
```

Every program starts at `fun main()`. `$name` inside a string inserts the value of `name`.

## Why Kotlin

- **Concise**: data classes, type inference and default arguments remove boilerplate.
- **Null-safe**: the type system separates values that may be `null` from those that cannot, so most `NullPointerException`s are caught at compile time.
- **Interoperable**: call Java from Kotlin and Kotlin from Java in the same project.
- **Expressive**: functions are values, and the standard library has rich collection operations.

```kotlin run
data class Book(val title: String, val year: Int)

fun main() {
    val books = listOf(Book("Dune", 1965), Book("Emma", 1815), Book("Neuromancer", 1984))
    val modern = books.filter { it.year > 1900 }.map { it.title }
    println(modern)
    println(books.maxBy { it.year })
}
```

```output
[Dune, Neuromancer]
Book(title=Neuromancer, year=1984)
```

## Setting up

Install a JDK (17 or newer) and the Kotlin compiler (`kotlinc`, from kotlinlang.org, SDKMAN or Homebrew), or use IntelliJ IDEA, which bundles everything.

```bash
kotlinc hello.kt -include-runtime -d hello.jar
java -jar hello.jar
```

**Try it** in this Academy does exactly that, so `kotlinc` and `java` must be on your PATH. Compiling takes a few seconds.

```quiz
? Where does a Kotlin program start?
* fun main()
- The first line of the file
- A class called Program

? What platform does Kotlin mainly run on?
* The Java Virtual Machine, with Java interoperability
- Only Android phones
- The .NET runtime

? What does "$name" do inside a string?
* Inserts the value of name
- Prints a dollar sign and the word name
- Declares a variable
```

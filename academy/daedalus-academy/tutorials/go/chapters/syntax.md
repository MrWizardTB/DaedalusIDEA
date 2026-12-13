# Packages and Program Structure

```go run
package main // 1. every file starts with its package

import ( // 2. the packages this file uses
    "fmt"
    "math"
    "strings"
)

const greeting = "hello" // 3. package-level declarations

func shout(s string) string {
    return strings.ToUpper(s) + "!"
}

func main() { // 4. the entry point
    fmt.Println(shout(greeting))
    fmt.Println(math.Sqrt(2))
}
```

```output
HELLO!
1.4142135623730951
```

## Exported names

A name that starts with a **capital letter** is *exported*: other packages can use it. `fmt.Println` and `math.Sqrt` are exported; a function called `shout` is private to its package. There are no `public` or `private` keywords.

## Semicolons and braces

Go needs no semicolons at the end of lines; the compiler inserts them. One consequence: an opening brace must be on the **same line** as its `if`, `for` or `func`. This does not compile:

```go
func main()
{                // syntax error: unexpected semicolon or newline before {
}
```

## Unused imports and variables are errors

Go refuses to compile a program with an unused import or an unused local variable. It keeps code clean, and the blank identifier `_` lets you ignore a value on purpose:

```go run
package main

import "fmt"

func divide(a, b int) (int, int) {
    return a / b, a % b
}

func main() {
    q, _ := divide(17, 5) // ignore the remainder
    fmt.Println(q)
}
```

```output
3
```

## Printing

```go run
package main

import "fmt"

func main() {
    name, age := "Ada", 36
    fmt.Println("name:", name, "age:", age) // spaces between values
    fmt.Printf("%s is %d years old\n", name, age)
    fmt.Printf("%v | %+v | %T\n", age, struct{ X int }{3}, age)
    s := fmt.Sprintf("%05.1f", 3.14159)
    fmt.Println(s)
}
```

```output
name: Ada age: 36
Ada is 36 years old
36 | {X:3} | int
003.1
```

`%v` prints any value in a default format, `%+v` adds field names, and `%T` prints the type.

```quiz
? Which function can other packages call?
- shout
* Shout
- _shout

? What happens if you import a package and never use it?
- A warning
* A compile error
- Nothing

? What does `%T` print?
* The type of the value
- The value in quotes
- A tab
```

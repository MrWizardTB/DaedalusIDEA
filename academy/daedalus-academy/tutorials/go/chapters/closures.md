# Closures and defer

## Closures

A function literal can use variables from the function around it. It keeps them alive even after that function returns. This combination is a **closure**:

```go run
package main

import "fmt"

func counter() func() int {
    count := 0
    return func() int {
        count++
        return count
    }
}

func main() {
    next := counter()
    fmt.Println(next(), next(), next())

    other := counter() // a separate count
    fmt.Println(other())
}
```

```output
1 2 3
1
```

Each call to `counter` creates a new `count`, and the returned function keeps its own.

## defer

`defer` schedules a call to run when the surrounding function returns, however it returns. It is used to clean up: close files, unlock mutexes, stop timers.

```go run
package main

import "fmt"

func work() {
    fmt.Println("open resource")
    defer fmt.Println("close resource") // runs last
    fmt.Println("use resource")
}

func main() {
    work()
    for i := 1; i <= 3; i++ {
        defer fmt.Println("deferred", i)
    }
    fmt.Println("main ends")
}
```

```output
open resource
use resource
close resource
main ends
deferred 3
deferred 2
deferred 1
```

![Deferred calls run in reverse order, like a stack](images/defer.svg)

Deferred calls run **last in, first out**. The arguments are evaluated when `defer` runs, not when the call happens.

## panic and recover

`panic` stops normal execution, runs deferred calls and crashes the program, unless a deferred function calls `recover`. Panics are for bugs and impossible situations; ordinary failures use error values.

```go run
package main

import "fmt"

func safeDivide(a, b int) (result int, err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("recovered: %v", r)
        }
    }()
    return a / b, nil
}

func main() {
    fmt.Println(safeDivide(10, 2))
    fmt.Println(safeDivide(1, 0))
}
```

```output
5 <nil>
0 recovered: runtime error: integer divide by zero
```

```quiz
? In what order do three deferred calls run?
- In the order they were written
* In reverse order (last in, first out)
- In random order

? What does the closure returned by `counter()` keep?
* Its own count variable, which survives after counter returns
- A copy of count that never changes
- Nothing: count is gone when counter returns

? What should ordinary failures (like a missing file) use?
- panic
* Error values
- recover
```

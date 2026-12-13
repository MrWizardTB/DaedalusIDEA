# Functions

```go run
package main

import "fmt"

func add(a, b int) int { // parameters of the same type can share it
    return a + b
}

func greet(name string) {
    fmt.Println("Hello,", name)
}

func main() {
    greet("Gopher")
    fmt.Println(add(2, 3))
}
```

```output
Hello, Gopher
5
```

The type comes **after** the name, both for parameters and for the result.

## Multiple results

A function can return several values. This is how Go returns a result together with an error:

```go run
package main

import (
    "errors"
    "fmt"
)

func divide(a, b float64) (float64, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

func main() {
    if q, err := divide(10, 4); err == nil {
        fmt.Println(q)
    }
    _, err := divide(1, 0)
    fmt.Println("error:", err)
}
```

```output
2.5
error: division by zero
```

## Named results

Results can have names. They start at their zero values, and a bare `return` returns them. Use this for short functions only; in long ones it hides what is returned.

```go run
package main

import "fmt"

func stats(nums []int) (min, max int) {
    min, max = nums[0], nums[0]
    for _, n := range nums {
        if n < min {
            min = n
        }
        if n > max {
            max = n
        }
    }
    return
}

func main() {
    lo, hi := stats([]int{7, 2, 9, 4})
    fmt.Println(lo, hi)
}
```

```output
2 9
```

## Variadic functions

`...T` accepts any number of arguments as a slice. Pass an existing slice with `s...`:

```go run
package main

import "fmt"

func sum(nums ...int) int {
    total := 0
    for _, n := range nums {
        total += n
    }
    return total
}

func main() {
    fmt.Println(sum())
    fmt.Println(sum(1, 2, 3))
    values := []int{10, 20, 30}
    fmt.Println(sum(values...))
}
```

```output
0
6
60
```

## Functions are values

Functions can be stored in variables and passed to other functions:

```go run
package main

import "fmt"

func apply(nums []int, f func(int) int) []int {
    out := make([]int, 0, len(nums))
    for _, n := range nums {
        out = append(out, f(n))
    }
    return out
}

func double(n int) int { return n * 2 }

func main() {
    fmt.Println(apply([]int{1, 2, 3}, double))
    fmt.Println(apply([]int{1, 2, 3}, func(n int) int { return n * n }))
}
```

```output
[2 4 6]
[1 4 9]
```

```quiz
? How does Go usually return an error from a function?
* As an extra result, often the last one
- By throwing it
- Through a global variable

? How do you pass a slice `s` to `func sum(nums ...int)`?
- sum(s)
* sum(s...)
- sum(...s)

? What do named results start as?
- Undefined
* Their zero values
- nil, always
```

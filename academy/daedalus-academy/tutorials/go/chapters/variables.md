# Variables, Types and Constants

## Declaring variables

```go run
package main

import "fmt"

func main() {
    var a int = 10      // full form
    var b = 2.5         // type inferred: float64
    c := "short form"   // := declares and assigns (inside functions only)
    var d bool          // zero value: false

    x, y := 1, 2
    x, y = y, x         // swap
    fmt.Println(a, b, c, d, x, y)
}
```

```output
10 2.5 short form false 2 1
```

`:=` is the everyday form inside functions. `var` is used at package level, or when you want the zero value.

## Zero values

Every variable starts with a **zero value**, so there is no uninitialised memory:

```go run
package main

import "fmt"

func main() {
    var i int
    var f float64
    var s string
    var ok bool
    var p *int
    fmt.Printf("%v %v %q %v %v\n", i, f, s, ok, p)
}
```

```output
0 0 "" false <nil>
```

## Basic types

| Type | Holds |
|---|---|
| `int`, `int8` … `int64` | signed integers (`int` is 64-bit on 64-bit systems) |
| `uint`, `uint8` … `uint64` | unsigned integers |
| `float32`, `float64` | decimals (`float64` is the default) |
| `bool` | `true` / `false` |
| `string` | immutable UTF-8 text |
| `byte` | alias for `uint8` |
| `rune` | alias for `int32`, one Unicode code point |

## No automatic conversions

Go never converts between types for you, even between `int` and `float64`. Convert explicitly with `T(value)`:

```go run
package main

import "fmt"

func main() {
    count := 7
    total := 10.5
    // avg := total / count       // error: mismatched types
    avg := total / float64(count)
    fmt.Printf("%.2f\n", avg)
    price := 9.99
    fmt.Println(int(price))       // truncates
}
```

```output
1.50
9
```

## Constants and iota

`const` values are fixed when the program compiles. `iota` counts up inside a `const` block, which is how Go writes enumerations:

```go run
package main

import "fmt"

const Pi = 3.14159

type Weekday int

const (
    Sunday Weekday = iota // 0
    Monday                // 1
    Tuesday               // 2
)

const (
    KB = 1 << (10 * (iota + 1)) // 1024
    MB                          // 1048576
)

func main() {
    fmt.Println(Pi, Sunday, Tuesday, KB, MB)
}
```

```output
3.14159 0 2 1024 1048576
```

```quiz
? What is the zero value of a string?
- nil
* "" (the empty string)
- "0"

? Why doesn't `total / count` compile when total is float64 and count is int?
* Go never converts between numeric types automatically
- Division is not allowed on floats
- count must be declared with var

? Where can you use `:=`?
- Anywhere
* Only inside functions
- Only at package level
```

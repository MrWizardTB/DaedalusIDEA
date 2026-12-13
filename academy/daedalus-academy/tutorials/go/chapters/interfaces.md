# Interfaces

An interface is a set of method signatures. A type **satisfies** an interface simply by having those methods: there is no `implements` keyword.

```go run
package main

import (
    "fmt"
    "math"
)

type Shape interface {
    Area() float64
}

type Rect struct{ W, H float64 }
type Circle struct{ R float64 }

func (r Rect) Area() float64   { return r.W * r.H }
func (c Circle) Area() float64 { return math.Pi * c.R * c.R }

func total(shapes []Shape) float64 {
    sum := 0.0
    for _, s := range shapes {
        sum += s.Area()
    }
    return sum
}

func main() {
    shapes := []Shape{Rect{2, 3}, Circle{1}}
    fmt.Printf("%.2f\n", total(shapes))
}
```

```output
9.14
```

![Rect and Circle satisfy Shape just by having Area()](images/interface.svg)

Because satisfaction is implicit, you can define an interface for types you did not write, and small interfaces are common. The standard library's most famous one has a single method:

```go
type Writer interface {
    Write(p []byte) (n int, err error)
}
```

Files, network connections, buffers and HTTP responses are all `io.Writer`s, so `fmt.Fprintf` can write to any of them:

```go run
package main

import (
    "fmt"
    "os"
    "strings"
)

func main() {
    var sb strings.Builder
    fmt.Fprintf(&sb, "to a builder: %d\n", 1)
    fmt.Fprintf(os.Stdout, "to stdout: %d\n", 2)
    fmt.Print(sb.String())
}
```

```output
to stdout: 2
to a builder: 1
```

## The empty interface

`interface{}`, also written `any`, has no methods, so every type satisfies it. Use it sparingly: you lose type checking.

## Type assertions and type switches

To get the concrete value back out of an interface, use a type assertion (with "comma ok" to avoid a panic) or a type switch:

```go run
package main

import "fmt"

func describe(v any) string {
    switch x := v.(type) {
    case int:
        return fmt.Sprintf("int %d", x)
    case string:
        return fmt.Sprintf("string %q", x)
    case []int:
        return fmt.Sprintf("slice of %d ints", len(x))
    default:
        return fmt.Sprintf("other %T", x)
    }
}

func main() {
    var v any = "maze"
    if s, ok := v.(string); ok {
        fmt.Println("length", len(s))
    }
    for _, x := range []any{42, "go", []int{1, 2}, 2.5} {
        fmt.Println(describe(x))
    }
}
```

```output
length 4
int 42
string "go"
slice of 2 ints
other float64
```

## Accept interfaces, return structs

A common Go guideline: functions take the smallest interface they need (so callers can pass anything suitable) and return concrete types (so callers get everything the type offers).

```quiz
? How does a type declare that it implements an interface in Go?
- With the implements keyword
* It does not: having the methods is enough
- By embedding the interface

? Which types satisfy `any`?
* Every type
- Only structs
- Only pointer types

? What does `s, ok := v.(string)` do when v holds an int?
- Panics
* Sets ok to false and s to ""
- Converts the int to a string
```

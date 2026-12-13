# Generics

Since Go 1.18, functions and types can take **type parameters** in square brackets. You write one function that works for many types, and the compiler still checks every call.

```go run
package main

import "fmt"

func Map[T, U any](items []T, f func(T) U) []U {
    out := make([]U, 0, len(items))
    for _, it := range items {
        out = append(out, f(it))
    }
    return out
}

func main() {
    nums := []int{1, 2, 3}
    fmt.Println(Map(nums, func(n int) int { return n * n }))
    fmt.Println(Map(nums, func(n int) string { return fmt.Sprint("#", n) }))
}
```

```output
[1 4 9]
[#1 #2 #3]
```

The compiler infers `T` and `U` from the arguments, so you rarely write them out.

## Constraints

A type parameter's **constraint** says what the type must support. `any` allows everything; `comparable` allows `==`; `cmp.Ordered` allows `<` and `>`. You can also list types yourself:

```go run
package main

import (
    "cmp"
    "fmt"
)

type Number interface {
    ~int | ~int64 | ~float64
}

func Sum[T Number](xs []T) T {
    var total T
    for _, x := range xs {
        total += x
    }
    return total
}

func Max[T cmp.Ordered](a, b T) T {
    if a > b {
        return a
    }
    return b
}

func main() {
    fmt.Println(Sum([]int{1, 2, 3}))
    fmt.Println(Sum([]float64{1.5, 2.25}))
    fmt.Println(Max("pear", "apple"), Max(3, 9))
}
```

```output
6
3.75
pear 9
```

`~int` means "int or any type whose underlying type is int", such as `type Celsius int`.

## Generic types

```go run
package main

import "fmt"

type Stack[T any] struct {
    items []T
}

func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }

func (s *Stack[T]) Pop() (T, bool) {
    var zero T
    if len(s.items) == 0 {
        return zero, false
    }
    v := s.items[len(s.items)-1]
    s.items = s.items[:len(s.items)-1]
    return v, true
}

func main() {
    var s Stack[string]
    s.Push("a")
    s.Push("b")
    v, _ := s.Pop()
    fmt.Println(v, len(s.items))
    _, ok := (&Stack[int]{}).Pop()
    fmt.Println(ok)
}
```

```output
b 1
false
```

## When to use generics

Use them for containers and algorithms that really are the same for every type (stacks, sets, `Map`, `Filter`). If an interface with methods describes what you need, an interface is usually simpler.

```quiz
? What does the constraint `comparable` allow?
* Using == and != on the type
- Using < and >
- Any type, without restrictions

? What does `~int` in a constraint include?
- Only int
* int and any type whose underlying type is int
- All integer types

? Do you usually have to write `Map[int, string](…)` explicitly?
- Yes, always
* No, the compiler usually infers the type arguments
- Only for slices
```

# Pointers

A pointer holds the memory address of a value. `&x` takes the address of `x`; `*p` reaches the value that `p` points to. Go has pointers but no pointer arithmetic, so they are much safer than in C.

```go run
package main

import "fmt"

func main() {
    x := 10
    p := &x // p has type *int
    fmt.Println(*p)
    *p = 20 // change x through p
    fmt.Println(x)
    fmt.Println(p == &x)
}
```

```output
10
20
true
```

## Why pointers?

Go passes everything **by value**: a function gets a copy. To let a function change the caller's variable, pass a pointer:

```go run
package main

import "fmt"

func resetValue(n int) { n = 0 }
func resetPointer(n *int) { *n = 0 }

func main() {
    a, b := 5, 5
    resetValue(a)
    resetPointer(&b)
    fmt.Println(a, b)
}
```

```output
5 0
```

![The copy changes nothing; the pointer reaches the original](images/pointer-param.svg)

Pointers also avoid copying big structs, which matters in hot loops.

## new and nil

`new(T)` allocates a zero `T` and returns its address. A pointer that points nowhere is `nil`, and following a `nil` pointer panics:

```go run
package main

import "fmt"

func main() {
    p := new(int)
    *p += 3
    fmt.Println(*p)

    var q *int
    fmt.Println(q == nil)
    if q != nil {
        fmt.Println(*q)
    }
}
```

```output
3
true
```

## Returning a pointer to a local is fine

In C, returning the address of a local variable is a bug. In Go it is safe: the compiler notices the value *escapes* and puts it on the heap.

```go run
package main

import "fmt"

type Point struct{ X, Y int }

func newPoint(x, y int) *Point {
    p := Point{x, y}
    return &p // safe in Go
}

func main() {
    p := newPoint(3, 4)
    p.X = 10 // Go follows the pointer automatically for fields
    fmt.Println(*p)
}
```

```output
{10 4}
```

```quiz
? What does `*p = 20` do when `p := &x`?
* Sets x to 20
- Sets p to 20
- Makes p point to address 20

? Is it safe in Go to return the address of a local variable?
- No, it is a dangling pointer like in C
* Yes, the compiler moves it to the heap
- Only for ints

? Does Go allow `p++` to move a pointer to the next element?
- Yes
* No, Go has no pointer arithmetic
- Only on arrays
```

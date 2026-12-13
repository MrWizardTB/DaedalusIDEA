# Arrays and Slices

## Arrays

An array has a fixed length that is part of its type: `[3]int` and `[4]int` are different types. Arrays are values, so assigning one copies all its elements.

```go run
package main

import "fmt"

func main() {
    a := [3]int{10, 20, 30}
    b := a        // a full copy
    b[0] = 99
    fmt.Println(a, b, len(a))
}
```

```output
[10 20 30] [99 20 30] 3
```

You will rarely use arrays directly. **Slices** are what Go code uses every day.

## Slices

A slice is a view of an underlying array: a pointer to the first element, a **length** and a **capacity**.

![A slice header points into an array](images/slice.svg)

```go run
package main

import "fmt"

func main() {
    nums := []int{1, 2, 3, 4, 5} // a slice literal
    part := nums[1:4]            // elements 1, 2, 3
    fmt.Println(part, len(part), cap(part))

    part[0] = 200 // changes nums too: same array
    fmt.Println(nums)
}
```

```output
[2 3 4] 3 4
[1 200 3 4 5]
```

`s[low:high]` includes `low` and excludes `high`. Either side may be left out: `s[:2]`, `s[2:]`, `s[:]`.

## append

`append` adds elements and returns the slice. When the capacity runs out, it allocates a bigger array and copies the elements, so **always use the returned value**:

```go run
package main

import "fmt"

func main() {
    var s []int // nil slice: len 0, cap 0
    for i := 1; i <= 6; i++ {
        s = append(s, i)
        fmt.Println(len(s), cap(s), s)
    }
}
```

```output
1 1 [1]
2 2 [1 2]
3 4 [1 2 3]
4 4 [1 2 3 4]
5 8 [1 2 3 4 5]
6 8 [1 2 3 4 5 6]
```

## make and copy

`make([]T, len, cap)` creates a slice with room set aside. `copy(dst, src)` copies elements and returns how many it copied:

```go run
package main

import "fmt"

func main() {
    buf := make([]string, 0, 10)
    buf = append(buf, "a", "b", "c")
    fmt.Println(len(buf), cap(buf))

    clone := make([]string, len(buf))
    n := copy(clone, buf)
    clone[0] = "z"
    fmt.Println(n, buf, clone)
}
```

```output
3 10
3 [a b c] [z b c]
```

## The slices package

Since Go 1.21 the standard `slices` package has the common operations:

```go run
package main

import (
    "fmt"
    "slices"
)

func main() {
    v := []int{5, 2, 8, 1}
    slices.Sort(v)
    fmt.Println(v)
    fmt.Println(slices.Contains(v, 8), slices.Index(v, 5))
    fmt.Println(slices.Max(v))
    slices.Reverse(v)
    fmt.Println(v)
}
```

```output
[1 2 5 8]
true 2
8
[8 5 2 1]
```

## Two dimensions

```go run
package main

import "fmt"

func main() {
    grid := [][]int{
        {1, 2, 3},
        {4, 5, 6},
    }
    for _, row := range grid {
        fmt.Println(row)
    }
    fmt.Println(grid[1][2])
}
```

```output
[1 2 3]
[4 5 6]
6
```

```quiz
? `part := nums[1:4]`, then `part[0] = 200`. What happens to nums?
* nums[1] becomes 200, because both share one array
- Nothing: part is a copy
- It does not compile

? Why must you write `s = append(s, x)`?
- append prints a warning otherwise
* append may return a slice backed by a new, larger array
- It is only a style rule

? What do `[3]int` and `[4]int` have in common?
- They are the same type
* Nothing: the length is part of an array's type
- Both are slices
```

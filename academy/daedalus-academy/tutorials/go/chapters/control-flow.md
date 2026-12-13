# if, switch and for

## if

No brackets around the condition, but braces are required. An `if` can start with a short statement whose variables live only inside the `if`:

```go run
package main

import (
    "fmt"
    "strconv"
)

func main() {
    temp := 24
    if temp > 30 {
        fmt.Println("hot")
    } else if temp > 15 {
        fmt.Println("mild")
    } else {
        fmt.Println("cold")
    }

    if n, err := strconv.Atoi("12"); err == nil {
        fmt.Println("parsed", n*2)
    }
}
```

```output
mild
parsed 24
```

## switch

Go's `switch` does not fall through, so no `break` is needed. A case can list several values, and a `switch` with no value works like a clean `if`/`else` chain:

```go run
package main

import "fmt"

func main() {
    day := "sat"
    switch day {
    case "sat", "sun":
        fmt.Println("weekend")
    default:
        fmt.Println("weekday")
    }

    score := 82
    switch {
    case score >= 90:
        fmt.Println("A")
    case score >= 80:
        fmt.Println("B")
    default:
        fmt.Println("C or lower")
    }
}
```

```output
weekend
B
```

## for: the only loop

Go has a single loop keyword, `for`, in three shapes:

```go run
package main

import "fmt"

func main() {
    // classic three-part loop
    for i := 0; i < 3; i++ {
        fmt.Print(i, " ")
    }
    fmt.Println()

    // while-style loop
    n := 1
    for n < 100 {
        n *= 3
    }
    fmt.Println(n)

    // infinite loop with break
    count := 0
    for {
        count++
        if count == 5 {
            break
        }
    }
    fmt.Println(count)
}
```

```output
0 1 2 
243
5
```

## range

`range` walks over slices, strings, maps, channels and (since Go 1.22) integers:

```go run
package main

import "fmt"

func main() {
    fruits := []string{"apple", "pear", "plum"}
    for i, f := range fruits {
        fmt.Println(i, f)
    }
    for i := range 3 {
        fmt.Print(i, " ")
    }
    fmt.Println()
}
```

```output
0 apple
1 pear
2 plum
0 1 2 
```

Use `_` to skip the index: `for _, f := range fruits`.

```quiz
? How many loop keywords does Go have?
* One: for
- Two: for and while
- Three

? Does a Go switch case fall through to the next case?
- Yes, unless you write break
* No
- Only for strings

? In `if n, err := f(); err == nil { … }`, where can n be used?
- Everywhere in the function
* Only inside the if (and its else branches)
- Nowhere
```

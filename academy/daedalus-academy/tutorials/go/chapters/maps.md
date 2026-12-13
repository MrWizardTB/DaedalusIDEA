# Maps

A map links keys to values. Lookups, inserts and deletes are fast on average, whatever the size.

```go run
package main

import "fmt"

func main() {
    ages := map[string]int{
        "Ada":  36,
        "Alan": 41,
    }
    ages["Grace"] = 85 // add
    ages["Ada"] = 37   // change
    delete(ages, "Alan")
    fmt.Println(ages, len(ages))
}
```

```output
map[Ada:37 Grace:85] 2
```

`fmt.Println` prints maps with sorted keys, but the map itself has **no order**.

## Missing keys and "comma ok"

Reading a missing key gives the zero value. To tell "missing" apart from "present with value 0", use the two-value form:

```go run
package main

import "fmt"

func main() {
    stock := map[string]int{"apples": 0, "pears": 4}
    fmt.Println(stock["plums"]) // 0, but is it there?

    if n, ok := stock["apples"]; ok {
        fmt.Println("apples in the map:", n)
    }
    if _, ok := stock["plums"]; !ok {
        fmt.Println("no plums entry")
    }
}
```

```output
0
apples in the map: 0
no plums entry
```

## Iterating

`range` over a map gives keys and values in an unspecified order that changes between runs. Sort the keys when the order matters:

```go run
package main

import (
    "fmt"
    "maps"
    "slices"
)

func main() {
    prices := map[string]float64{"tea": 2.5, "coffee": 3.0, "juice": 4.0}
    keys := slices.Sorted(maps.Keys(prices))
    for _, k := range keys {
        fmt.Printf("%-7s %.2f\n", k, prices[k])
    }
}
```

```output
coffee  3.00
juice   4.00
tea     2.50
```

## Counting words

```go run
package main

import (
    "fmt"
    "strings"
)

func main() {
    text := "the cat and the hat and the bat"
    counts := make(map[string]int)
    for _, w := range strings.Fields(text) {
        counts[w]++ // the zero value makes this work
    }
    fmt.Println(counts)
}
```

```output
map[and:2 bat:1 cat:1 hat:1 the:3]
```

## nil maps

A declared but unmade map is `nil`. Reading from it is fine, but writing to it panics. Create maps with a literal or `make` before writing.

```go
var m map[string]int
m["x"] = 1 // panic: assignment to entry in nil map
```

## Sets

Go has no set type; a `map[T]bool` or `map[T]struct{}` does the job:

```go run
package main

import "fmt"

func main() {
    seen := map[string]bool{}
    for _, tag := range []string{"go", "cli", "go", "web", "cli"} {
        seen[tag] = true
    }
    fmt.Println(len(seen), seen["go"], seen["rust"])
}
```

```output
3 true false
```

```quiz
? What does `m["missing"]` return for a map[string]int?
- An error
* 0, the zero value
- nil

? How do you know whether a key is really in the map?
* v, ok := m[key]
- m.has(key)
- m[key] != nil

? In what order does `for k, v := range m` visit keys?
- Insertion order
- Sorted order
* No guaranteed order
```

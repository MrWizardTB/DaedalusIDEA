# Methods

A method is a function with a **receiver**: the value it is called on. You can declare methods on any type defined in your package, not only structs.

```go run
package main

import (
    "fmt"
    "math"
)

type Circle struct{ R float64 }

func (c Circle) Area() float64 { // value receiver
    return math.Pi * c.R * c.R
}

type Celsius float64

func (t Celsius) Fahrenheit() float64 {
    return float64(t)*9/5 + 32
}

func main() {
    c := Circle{R: 2}
    fmt.Printf("%.2f\n", c.Area())
    fmt.Println(Celsius(100).Fahrenheit())
}
```

```output
12.57
212
```

## Pointer receivers

A value receiver gets a **copy**. To change the receiver, use a pointer receiver `(c *Counter)`:

```go run
package main

import "fmt"

type Counter struct{ n int }

func (c Counter) IncCopy() { c.n++ }  // changes a copy
func (c *Counter) Inc()    { c.n++ }  // changes the original
func (c Counter) Value() int { return c.n }

func main() {
    var c Counter
    c.IncCopy()
    c.Inc()
    c.Inc()
    fmt.Println(c.Value())
}
```

```output
2
```

Go takes the address for you: `c.Inc()` works on an addressable value and means `(&c).Inc()`.

**Rule of thumb:** use pointer receivers when the method changes the receiver or the struct is large, and keep all methods of a type consistent.

## The Stringer interface

A type with a `String() string` method controls how `fmt` prints it:

```go run
package main

import "fmt"

type Money int // cents

func (m Money) String() string {
    return fmt.Sprintf("$%d.%02d", m/100, m%100)
}

func main() {
    price := Money(1999)
    fmt.Println(price)
    fmt.Printf("total: %v\n", price*3)
}
```

```output
$19.99
total: $59.97
```

## Method values

A method bound to a value can be passed around like a function:

```go run
package main

import "fmt"

type Greeter struct{ Name string }

func (g Greeter) Hello(who string) string {
    return g.Name + " says hello to " + who
}

func main() {
    hello := Greeter{"Ada"}.Hello
    for _, who := range []string{"Alan", "Grace"} {
        fmt.Println(hello(who))
    }
}
```

```output
Ada says hello to Alan
Ada says hello to Grace
```

```quiz
? A method with a value receiver changes a field. Does the caller see it?
- Yes
* No, the method changed a copy
- Only for pointers to structs

? When should you use a pointer receiver?
* When the method changes the receiver or the struct is large
- Always
- Only on types that are not structs

? Which method makes fmt.Println print a type your way?
- Print()
- Format()
* String() string
```

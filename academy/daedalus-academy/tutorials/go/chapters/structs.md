# Structs

A struct groups named fields into one type. It is Go's main way to model data.

```go run
package main

import "fmt"

type Book struct {
    Title  string
    Author string
    Pages  int
}

func main() {
    b := Book{Title: "Dune", Author: "Frank Herbert", Pages: 412}
    b.Pages = 896
    fmt.Println(b.Title, b.Pages)
    fmt.Printf("%+v\n", b)

    var empty Book // every field has its zero value
    fmt.Printf("%q %d\n", empty.Title, empty.Pages)
}
```

```output
Dune 896
{Title:Dune Author:Frank Herbert Pages:896}
"" 0
```

Write field names in literals (`Title: "Dune"`). It stays correct when fields are added or reordered.

## Structs are values

Assigning a struct copies it. Use a pointer when you want to share one:

```go run
package main

import "fmt"

type Counter struct{ N int }

func main() {
    a := Counter{1}
    b := a      // copy
    b.N = 2
    c := &a     // pointer to a
    c.N = 3     // same as (*c).N
    fmt.Println(a.N, b.N)
}
```

```output
3 2
```

## Constructor functions

Go has no constructors. By convention, a function called `NewThing` builds a valid value:

```go run
package main

import (
    "errors"
    "fmt"
)

type Account struct {
    Owner   string
    balance float64 // lower case: private to the package
}

func NewAccount(owner string) (*Account, error) {
    if owner == "" {
        return nil, errors.New("owner is required")
    }
    return &Account{Owner: owner}, nil
}

func main() {
    a, err := NewAccount("Ada")
    fmt.Println(a.Owner, a.balance, err)
    _, err = NewAccount("")
    fmt.Println(err)
}
```

```output
Ada 0 <nil>
owner is required
```

## Embedding

A struct can **embed** another type. The embedded type's fields and methods are *promoted*, so they can be used as if they were declared directly. This is composition, not inheritance:

```go run
package main

import "fmt"

type Address struct {
    City, Country string
}

type Person struct {
    Name string
    Address // embedded
}

func main() {
    p := Person{Name: "Ada", Address: Address{"London", "UK"}}
    fmt.Println(p.City)         // promoted field
    fmt.Println(p.Address.City) // still reachable by name
}
```

```output
London
London
```

## Struct tags

Tags are metadata that packages like `encoding/json` read:

```go run
package main

import (
    "encoding/json"
    "fmt"
)

type User struct {
    Name  string `json:"name"`
    Email string `json:"email,omitempty"`
    Admin bool   `json:"-"`
}

func main() {
    out, _ := json.Marshal(User{Name: "Ada", Admin: true})
    fmt.Println(string(out))

    var u User
    _ = json.Unmarshal([]byte(`{"name":"Grace","email":"g@navy.mil"}`), &u)
    fmt.Printf("%+v\n", u)
}
```

```output
{"name":"Ada"}
{Name:Grace Email:g@navy.mil Admin:false}
```

```quiz
? `b := a` where a is a struct. Does changing b change a?
- Yes
* No, b is a copy
- Only for exported fields

? What does embedding a struct give you?
* Its fields and methods are promoted to the outer struct
- Inheritance with virtual methods
- A pointer to a shared value

? What does `json:"-"` on a field mean?
- The field is required
* encoding/json skips the field
- The field is renamed to "-"
```

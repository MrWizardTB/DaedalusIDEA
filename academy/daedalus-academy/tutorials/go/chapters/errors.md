# Errors

In Go, an error is an ordinary value of the built-in `error` interface:

```go
type error interface {
    Error() string
}
```

Functions that can fail return an `error` as their last result, and the caller checks it right away.

```go run
package main

import (
    "fmt"
    "os"
)

func main() {
    data, err := os.ReadFile("does-not-exist.txt")
    if err != nil {
        fmt.Println("error:", err)
        return
    }
    fmt.Println(len(data))
}
```

```output
error: open does-not-exist.txt: no such file or directory
```

`if err != nil { … }` appears all over Go code. It is verbose, but every failure point is visible.

## Creating errors

```go run
package main

import (
    "errors"
    "fmt"
)

func withdraw(balance, amount int) (int, error) {
    if amount <= 0 {
        return balance, errors.New("amount must be positive")
    }
    if amount > balance {
        return balance, fmt.Errorf("cannot withdraw %d: balance is %d", amount, balance)
    }
    return balance - amount, nil
}

func main() {
    fmt.Println(withdraw(100, 30))
    fmt.Println(withdraw(100, 300))
    fmt.Println(withdraw(100, -1))
}
```

```output
70 <nil>
100 cannot withdraw 300: balance is 100
100 amount must be positive
```

## Wrapping and inspecting

`fmt.Errorf` with `%w` wraps an error, adding context while keeping the original. `errors.Is` looks for a specific error anywhere in the chain, and `errors.As` finds one of a specific type:

![Each layer wraps the error with context](images/error-wrap.svg)

```go run
package main

import (
    "errors"
    "fmt"
)

var ErrNotFound = errors.New("not found")

type ValidationError struct{ Field string }

func (e *ValidationError) Error() string { return "invalid " + e.Field }

func findUser(id int) error {
    if id < 0 {
        return &ValidationError{Field: "id"}
    }
    return ErrNotFound
}

func loadProfile(id int) error {
    if err := findUser(id); err != nil {
        return fmt.Errorf("load profile %d: %w", id, err)
    }
    return nil
}

func main() {
    err := loadProfile(7)
    fmt.Println(err)
    fmt.Println(errors.Is(err, ErrNotFound))

    err = loadProfile(-1)
    var ve *ValidationError
    if errors.As(err, &ve) {
        fmt.Println("bad field:", ve.Field)
    }
}
```

```output
load profile 7: not found
true
bad field: id
```

## Guidelines

- Handle each error once: either deal with it or return it (with context), not both.
- Error messages are lower case and have no trailing punctuation, because they get wrapped: `load profile 7: not found`.
- Use `panic` only for programming errors, never for expected failures like missing files.

```quiz
? What is an error in Go?
- An exception class
* A value of the error interface, which has an Error() string method
- A special return code

? What does `%w` in fmt.Errorf do?
* Wraps the original error so errors.Is and errors.As can still find it
- Prints the error in bold
- Converts the error to a warning

? Which function checks for a specific sentinel error in a wrapped chain?
- errors.As
* errors.Is
- errors.Unwrap only
```

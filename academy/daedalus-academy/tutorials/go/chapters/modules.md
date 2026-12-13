# Modules, Packages and Testing

## Modules

A **module** is a project: a folder tree with a `go.mod` file at the top.

```bash
mkdir shop && cd shop
go mod init example.com/shop
```

`go.mod` records the module path, the Go version and the dependencies:

```
module example.com/shop

go 1.22

require github.com/google/uuid v1.6.0
```

Add a dependency with `go get github.com/google/uuid`, and remove unused ones with `go mod tidy`. Go downloads dependencies itself and records their checksums in `go.sum`.

## Packages

Each folder is one package. A typical layout:

```
shop/
├── go.mod
├── main.go            package main
└── cart/
    ├── cart.go        package cart
    └── cart_test.go   tests for package cart
```

`main.go` imports the package by module path plus folder: `import "example.com/shop/cart"`, then calls `cart.New()`. Only capitalised names are visible outside the package.

## Writing tests

Tests live in `_test.go` files next to the code. A test is a function `TestXxx(t *testing.T)`; `go test ./...` finds and runs them all.

```go
// cart/cart_test.go
package cart

import "testing"

func TestTotal(t *testing.T) {
    c := New()
    c.Add("tea", 250)
    c.Add("jam", 400)
    if got := c.Total(); got != 650 {
        t.Errorf("Total() = %d, want 650", got)
    }
}
```

## Table-driven tests

Go code usually tests many cases with one loop over a table. Here is the pattern, written so that it runs on its own:

```go run
package main

import "fmt"

func Abs(n int) int {
    if n < 0 {
        return -n
    }
    return n
}

func main() {
    tests := []struct {
        name string
        in   int
        want int
    }{
        {"positive", 5, 5},
        {"negative", -3, 3},
        {"zero", 0, 0},
    }
    failed := 0
    for _, tc := range tests {
        if got := Abs(tc.in); got != tc.want {
            fmt.Printf("FAIL %s: Abs(%d) = %d, want %d\n", tc.name, tc.in, got, tc.want)
            failed++
        } else {
            fmt.Printf("ok   %s\n", tc.name)
        }
    }
    fmt.Println(failed, "failed")
}
```

```output
ok   positive
ok   negative
ok   zero
0 failed
```

In a real `_test.go` file, the loop body calls `t.Run(tc.name, func(t *testing.T) { … })` so each case is reported separately.

## Useful commands

| Command | Does |
|---|---|
| `go test ./...` | run every test in the module |
| `go test -run TestTotal -v` | run matching tests, verbosely |
| `go test -cover` | show test coverage |
| `go test -bench .` | run benchmarks (`BenchmarkXxx`) |
| `go vet ./...` | find suspicious code |

```quiz
? Which file makes a folder a Go module?
* go.mod
- main.go
- module.json

? What must a test function be called?
- test_total
* TestTotal (starting with Test, in a _test.go file)
- totalTest

? How many packages can one folder hold (ignoring _test packages)?
* One
- Two
- Any number
```

# Go Overview

Go (often called Golang) is a language designed at Google and released in 2009. Its creators wanted the speed of a compiled language with the simplicity of a scripting language, plus built-in support for doing many things at once.

Go powers much of today's cloud infrastructure: Docker, Kubernetes, Terraform and Prometheus are all written in Go.

## What Go is like

- **Small.** The language has only 25 keywords. There is usually one obvious way to write something.
- **Compiled and fast.** Programs compile in seconds to a single binary with no runtime to install.
- **Garbage collected.** Memory is freed for you.
- **Concurrent.** *Goroutines* and *channels* make it easy to run work in parallel.
- **Opinionated tools.** `gofmt` formats every Go file the same way, so style debates disappear.

```go run
package main

import "fmt"

func main() {
    fmt.Println("Hello, Go!")
}
```

```output
Hello, Go!
```

Every Go file belongs to a *package*. A program starts in the `main` function of package `main`, and `fmt` is the standard formatting package.

## No classes, no exceptions

Go deliberately leaves out some familiar features. It has **structs and methods** instead of classes, **interfaces** that a type satisfies without declaring it, and **error values** that functions return instead of exceptions. You will meet all three in this tutorial.

```go run
package main

import (
    "fmt"
    "strconv"
)

func main() {
    n, err := strconv.Atoi("42x")
    if err != nil {
        fmt.Println("could not parse:", err)
        return
    }
    fmt.Println(n)
}
```

```output
could not parse: strconv.Atoi: parsing "42x": invalid syntax
```

```quiz
? Where does a Go program start?
* In func main of package main
- In the first function of the file
- In a class called Main

? How do Go functions usually report failure?
- By throwing exceptions
* By returning an error value
- By printing to stderr

? Which tool gives every Go file the same formatting?
- go vet
* gofmt
- golint
```

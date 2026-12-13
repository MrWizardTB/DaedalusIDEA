# Installing and Running Go

Download Go from **go.dev/dl** (or `sudo apt install golang` / `brew install go`), then check it:

```bash
go version
```

## Running a program

```bash
go run main.go        # compile and run in one step
go build main.go      # write a binary called main
./main
```

`go run` is handy while you write code; `go build` makes a standalone program you can copy to another machine with the same operating system. **Try it** in this Academy uses `go run`.

```go run
package main

import "fmt"

func main() {
    fmt.Println("Built with go run")
    fmt.Println("2 to the 10th is", 1<<10)
}
```

```output
Built with go run
2 to the 10th is 1024
```

## Projects use modules

A real project has a `go.mod` file that names the module and its dependencies:

```bash
mkdir hello && cd hello
go mod init example.com/hello
go run .
```

The last chapter covers modules, packages and `go test`.

## Cross-compiling

Go can build for another operating system from yours by setting two variables:

```bash
GOOS=windows GOARCH=amd64 go build -o hello.exe .
```

## The go tool

| Command | Does |
|---|---|
| `go run` | compile and run |
| `go build` | compile to a binary |
| `go test` | run tests |
| `go fmt` | format code |
| `go vet` | report suspicious code |
| `go mod tidy` | tidy dependencies |

```quiz
? What does `go build` produce?
- A bytecode file for a virtual machine
* A standalone binary
- A zip file of the sources

? Which file describes a Go module and its dependencies?
* go.mod
- package.json
- Cargo.toml

? How do you build a Windows binary on Linux?
- You cannot
* Set GOOS=windows (and GOARCH) when running go build
- Install Windows first
```

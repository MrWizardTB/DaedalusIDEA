# Goroutines and WaitGroups

A **goroutine** is a function running concurrently with the rest of the program. Start one by putting `go` before a call. Goroutines are very cheap (a few kilobytes each), so a program can run hundreds of thousands of them.

```go run
package main

import (
    "fmt"
    "sync"
)

func main() {
    var wg sync.WaitGroup
    results := make([]int, 5)

    for i := range 5 {
        wg.Add(1)
        go func() {
            defer wg.Done()
            results[i] = i * i // each goroutine writes its own slot
        }()
    }

    wg.Wait() // block until every Done has been called
    fmt.Println(results)
}
```

```output
[0 1 4 9 16]
```

![main starts goroutines, then waits for all of them](images/goroutines.svg)

When `main` returns, the program ends, even if goroutines are still running. A `sync.WaitGroup` makes `main` wait: `Add` before starting, `Done` when finished, `Wait` to block.

Goroutines run in an unpredictable order. That is why each one writes to its own slot here instead of printing: printed lines would come out in a different order on each run.

## Data races and Mutex

When two goroutines change the same variable at the same time, updates get lost. A `sync.Mutex` lets only one goroutine at a time into a section of code:

```go run
package main

import (
    "fmt"
    "sync"
)

type SafeCounter struct {
    mu sync.Mutex
    n  int
}

func (c *SafeCounter) Inc() {
    c.mu.Lock()
    defer c.mu.Unlock()
    c.n++
}

func main() {
    var c SafeCounter
    var wg sync.WaitGroup
    for range 1000 {
        wg.Add(1)
        go func() {
            defer wg.Done()
            c.Inc()
        }()
    }
    wg.Wait()
    fmt.Println(c.n)
}
```

```output
1000
```

Without the mutex, the result would often be less than 1000. Run `go run -race main.go` and Go's race detector reports such bugs for you.

## sync.Once and atomic

- `sync.Once` runs a function exactly once, however many goroutines call it (good for lazy setup).
- The `sync/atomic` package offers lock-free counters such as `atomic.Int64`.

```go run
package main

import (
    "fmt"
    "sync"
    "sync/atomic"
)

func main() {
    var once sync.Once
    var hits atomic.Int64
    var wg sync.WaitGroup
    for range 10 {
        wg.Add(1)
        go func() {
            defer wg.Done()
            once.Do(func() { fmt.Println("setup runs once") })
            hits.Add(1)
        }()
    }
    wg.Wait()
    fmt.Println(hits.Load())
}
```

```output
setup runs once
10
```

```quiz
? What happens to running goroutines when main returns?
- main waits for them
* The program ends and they stop
- They keep running in the background

? What does wg.Wait() do?
* Blocks until the counter set by Add drops to zero via Done
- Pauses for one second
- Starts all goroutines

? Why use a Mutex around c.n++?
- To make it faster
* So only one goroutine changes n at a time and no update is lost
- Because ints cannot be shared
```

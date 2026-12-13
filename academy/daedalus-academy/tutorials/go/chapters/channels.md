# Channels and select

> Don't communicate by sharing memory; share memory by communicating.

A **channel** is a typed pipe between goroutines. One goroutine sends a value with `ch <- v`, another receives it with `v := <-ch`.

```go run
package main

import "fmt"

func main() {
    ch := make(chan string)
    go func() {
        ch <- "ping" // blocks until someone receives
    }()
    msg := <-ch // blocks until someone sends
    fmt.Println(msg)
}
```

```output
ping
```

An unbuffered channel makes the sender and receiver meet: each waits for the other. That synchronisation is often all you need.

## Buffered channels and close

`make(chan T, n)` has room for `n` values, so sends only block when the buffer is full. The sender calls `close` when it is done, and `range` receives until the channel is closed:

```go run
package main

import "fmt"

func produce(n int, out chan<- int) { // send-only channel
    for i := 1; i <= n; i++ {
        out <- i * i
    }
    close(out)
}

func main() {
    ch := make(chan int, 3)
    go produce(5, ch)
    for v := range ch {
        fmt.Print(v, " ")
    }
    fmt.Println()
}
```

```output
1 4 9 16 25 
```

## A pipeline

Channels connect stages. Each stage is a goroutine that reads from one channel and writes to the next:

![generate → square → print, connected by channels](images/pipeline.svg)

```go run
package main

import "fmt"

func generate(nums ...int) <-chan int {
    out := make(chan int)
    go func() {
        for _, n := range nums {
            out <- n
        }
        close(out)
    }()
    return out
}

func square(in <-chan int) <-chan int {
    out := make(chan int)
    go func() {
        for n := range in {
            out <- n * n
        }
        close(out)
    }()
    return out
}

func main() {
    for v := range square(generate(2, 3, 4)) {
        fmt.Println(v)
    }
}
```

```output
4
9
16
```

## Worker pool

```go run
package main

import (
    "fmt"
    "sync"
)

func main() {
    jobs := make(chan int, 10)
    results := make(chan int, 10)
    var wg sync.WaitGroup

    for w := 1; w <= 3; w++ { // three workers
        wg.Add(1)
        go func() {
            defer wg.Done()
            for j := range jobs {
                results <- j * 10
            }
        }()
    }
    for j := 1; j <= 6; j++ {
        jobs <- j
    }
    close(jobs)
    wg.Wait()
    close(results)

    sum := 0
    for r := range results {
        sum += r
    }
    fmt.Println("sum of results:", sum)
}
```

```output
sum of results: 210
```

## select

`select` waits on several channel operations and runs whichever is ready first. With `time.After` it gives you timeouts:

```go run
package main

import (
    "fmt"
    "time"
)

func main() {
    fast := make(chan string)
    go func() {
        time.Sleep(10 * time.Millisecond)
        fast <- "result"
    }()

    select {
    case r := <-fast:
        fmt.Println("got", r)
    case <-time.After(time.Second):
        fmt.Println("timeout")
    }

    slow := make(chan string) // nobody ever sends
    select {
    case r := <-slow:
        fmt.Println("got", r)
    case <-time.After(20 * time.Millisecond):
        fmt.Println("timeout")
    }
}
```

```output
got result
timeout
```

```quiz
? What does a send on an unbuffered channel do?
- Returns immediately
* Blocks until another goroutine receives the value
- Drops the value if nobody is listening

? When does `for v := range ch` stop?
* When the channel is closed and empty
- After one value
- Never

? What is select used for?
- Choosing a random goroutine
* Waiting on several channel operations at once
- Sorting channel values
```

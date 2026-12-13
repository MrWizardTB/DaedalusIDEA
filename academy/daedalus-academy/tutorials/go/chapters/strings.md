# Strings, Bytes and Runes

A Go string is an immutable sequence of **bytes**, normally holding UTF-8 text. Most characters you type in English are one byte, but others take two to four.

```go run
package main

import (
    "fmt"
    "unicode/utf8"
)

func main() {
    s := "héllo"
    fmt.Println(len(s))                    // bytes
    fmt.Println(utf8.RuneCountInString(s)) // characters
    fmt.Println(s[0], string(s[0]))        // a byte
}
```

```output
6
5
104 h
```

![The bytes and runes of "héllo"](images/runes.svg)

## Runes

A `rune` is one Unicode code point. `range` over a string decodes it rune by rune, and the index is the byte position:

```go run
package main

import "fmt"

func main() {
    for i, r := range "go€!" {
        fmt.Printf("%d:%c ", i, r)
    }
    fmt.Println()

    rs := []rune("héllo")
    rs[1] = 'e'
    fmt.Println(string(rs))
}
```

```output
0:g 1:o 2:€ 5:! 
hello
```

## The strings package

```go run
package main

import (
    "fmt"
    "strings"
)

func main() {
    s := "  Go is fun, Go is fast  "
    t := strings.TrimSpace(s)
    fmt.Println(t)
    fmt.Println(strings.ToUpper(t))
    fmt.Println(strings.Contains(t, "fun"), strings.Count(t, "Go"))
    fmt.Println(strings.ReplaceAll(t, "Go", "Gopher"))
    fmt.Println(strings.Split("a,b,c", ","))
    fmt.Println(strings.Join([]string{"x", "y", "z"}, "-"))
    fmt.Println(strings.HasPrefix(t, "Go"), strings.Index(t, "fast"))
}
```

```output
Go is fun, Go is fast
GO IS FUN, GO IS FAST
true 2
Gopher is fun, Gopher is fast
[a b c]
x-y-z
true 17
```

## Building strings

`+` makes a new string every time. In loops, use a `strings.Builder`:

```go run
package main

import (
    "fmt"
    "strings"
)

func main() {
    var b strings.Builder
    for i := 1; i <= 5; i++ {
        fmt.Fprintf(&b, "%d;", i)
    }
    fmt.Println(b.String())
}
```

```output
1;2;3;4;5;
```

## Converting numbers

`strconv` converts between strings and numbers. `string(65)` does **not** give "65"; it gives the character with code 65:

```go run
package main

import (
    "fmt"
    "strconv"
)

func main() {
    fmt.Println(strconv.Itoa(65), string(rune(65)))
    n, err := strconv.Atoi("123")
    fmt.Println(n+1, err)
    f, _ := strconv.ParseFloat("2.5", 64)
    fmt.Println(f * 2)
    fmt.Println(strconv.Quote("tab\there"))
}
```

```output
65 A
124 <nil>
5
"tab\there"
```

## Raw strings

Backticks make a raw string: no escapes, and it can span lines. They are handy for regular expressions and file paths.

```go run
package main

import "fmt"

func main() {
    path := `C:\Users\gopher\notes.txt`
    fmt.Println(path)
}
```

```output
C:\Users\gopher\notes.txt
```

```quiz
? What does `len("héllo")` return?
- 5
* 6, because é takes two bytes in UTF-8
- 10

? What does `range` over a string give you?
- Bytes
* Runes, with their byte index
- Words

? How do you turn the int 65 into the string "65"?
- string(65)
* strconv.Itoa(65)
- fmt.String(65)
```

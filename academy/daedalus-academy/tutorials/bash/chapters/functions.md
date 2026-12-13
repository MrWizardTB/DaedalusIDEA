# Functions, Arguments and Exit Codes

## Functions

```bash run
greet() {
    local name="$1"            # local: visible only inside the function
    local greeting="${2:-Hello}"
    echo "$greeting, $name!"
}

greet "Ada"
greet "Alan" "Good morning"
```

```output
Hello, Ada!
Good morning, Alan!
```

Inside a function (and in a script), the arguments are `$1`, `$2`, …:

| Variable | Holds |
|---|---|
| `$1` … `$9`, `${10}` | positional arguments |
| `$#` | how many arguments |
| `"$@"` | all arguments, each kept separate |
| `$0` | the script's name |
| `$?` | the exit status of the last command |

```bash run
show_args() {
    echo "got $# arguments"
    for arg in "$@"; do
        echo "  [$arg]"
    done
}

show_args one "two words" three
```

```output
got 3 arguments
  [one]
  [two words]
  [three]
```

Always write `"$@"` (with quotes) to pass arguments on unchanged.

## Returning values

A function's `return` sets its **exit status** (0–255), not a value. To return data, print it and capture the output with `$(…)`:

```bash run
add() {
    echo $(( $1 + $2 ))
}

is_even() {
    (( $1 % 2 == 0 ))          # the status of the last command is the function's status
}

sum=$(add 17 25)
echo "sum is $sum"
for n in 3 4; do
    if is_even "$n"; then echo "$n is even"; else echo "$n is odd"; fi
done
```

```output
sum is 42
3 is odd
4 is even
```

## Exit codes

Every command ends with a status: `0` for success, `1`–`255` for different failures. Scripts end with `exit N`.

```bash run
true; echo "true → $?"
false; echo "false → $?"
echo "maze" | grep -q "zzz"; echo "grep with no match → $?"
ls /no/such/dir 2>/dev/null; echo "ls of a missing dir → $?"

check_age() {
    [[ $1 =~ ^[0-9]+$ ]] || { echo "not a number: $1" >&2; return 2; }
    (( $1 >= 18 ))
}
check_age 30; echo "30 → $?"
check_age 12; echo "12 → $?"
check_age abc 2>/dev/null; echo "abc → $?"
```

```output
true → 0
false → 1
grep with no match → 1
ls of a missing dir → 2
30 → 0
12 → 1
abc → 2
```

`>&2` writes an error message to stderr, where it belongs.

```quiz
? How does a Bash function return a string to its caller?
* It prints it and the caller captures it with $(…)
- With return "text"
- By setting $0

? What does `local` do?
* Keeps a variable visible only inside the function
- Makes the variable read-only
- Exports it to child processes

? What exit status means a command succeeded?
- 1
* 0
- 255
```

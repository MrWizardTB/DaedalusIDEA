# Variables and Quoting

```bash run
name="Ada"            # no spaces around =
year=1843
echo "$name wrote her notes in $year"
echo "${name}'s notes"     # braces mark where the name ends
greeting="Hello, $name"
echo "$greeting"
```

```output
Ada wrote her notes in 1843
Ada's notes
Hello, Ada
```

- Assign with `name=value`, **without spaces** around `=` (with spaces, Bash would run a command called `name`).
- Read with `$name` or `${name}`.
- Every variable is a string; Bash does arithmetic only when you ask.

## Quoting

| Quotes | Effect |
|---|---|
| `"double"` | variables and `$(…)` are expanded; spaces are kept |
| `'single'` | everything is literal |
| none | the value is split at spaces and globs are expanded |

```bash run
file="my report.txt"
echo "$file"          # one argument
printf "[%s]\n" $file      # unquoted: split into two arguments!
printf "[%s]\n" "$file"    # quoted: one argument
echo 'Cost: $5 for $name'  # single quotes: nothing expanded
```

```output
my report.txt
[my]
[report.txt]
[my report.txt]
Cost: $5 for $name
```

![Quoted, the value stays one argument; unquoted, it splits](images/quoting.svg)

**Rule:** always put variables in double quotes, `"$var"`, unless you specifically want splitting.

## Arithmetic

```bash run
a=17 b=5
echo $(( a + b )) $(( a / b )) $(( a % b )) $(( a ** 2 ))
(( a++ ))
echo "a is now $a"
total=0
for n in 3 4 5; do (( total += n )); done
echo "total $total"
echo "scale=2; 17 / 5" | bc
```

```output
22 3 2 289
a is now 18
total 12
3.40
```

`$(( … ))` does whole-number arithmetic. For decimals, use `bc` or `awk`.

## Defaults and environment variables

```bash run
unset color
echo "${color:-blue}"        # use blue if color is unset or empty
port="${PORT:-8080}"
echo "port $port"
export APP_MODE=test         # export: child processes see it
bash -c 'echo "child sees APP_MODE=$APP_MODE"'
```

```output
blue
port 8080
child sees APP_MODE=test
```

Environment variables such as `HOME`, `PATH` and `USER` are set for every program. `PATH` lists the folders searched for commands.

```quiz
? What is wrong with `name = "Ada"`?
* The spaces make Bash run a command called name
- Strings need single quotes
- Nothing

? Why write "$file" with quotes?
* So a value with spaces stays one argument
- To make it read-only
- Quotes are required for every variable name

? What does `${color:-blue}` give when color is unset?
* blue
- An error
- An empty string
```

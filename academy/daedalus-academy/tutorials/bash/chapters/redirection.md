# Pipes and Redirection

Every command has three streams: **standard input** (stdin), **standard output** (stdout) and **standard error** (stderr). By default the input comes from the keyboard and both outputs go to the terminal. Redirection and pipes connect them elsewhere.

![A pipe connects one command's output to the next command's input](images/pipe.svg)

## Redirecting output

```bash run
cd "$(mktemp -d)"
echo "line one" > log.txt      # > replaces the file
echo "line two" >> log.txt     # >> appends
cat log.txt
wc -l < log.txt                # < feeds a file to stdin
```

```output
line one
line two
2
```

## Pipes

`|` sends one command's stdout into the next command's stdin. Small tools combined with pipes can answer surprisingly complex questions:

```bash run
printf "%s\n" apple banana apple cherry banana apple | sort | uniq -c | sort -rn | head -2
```

```output
      3 apple
      2 banana
```

Read it left to right: sort the lines so duplicates are adjacent, count each run with `uniq -c`, sort by count (highest first), keep the top two.

## Standard error

Errors go to stderr (stream 2), so `>` alone does not capture them:

```bash run
cd "$(mktemp -d)"
ls missing-file > out.txt 2> err.txt
echo "stdout: $(wc -c < out.txt) bytes"
echo "stderr: $(grep -c . err.txt) line"
ls missing-file 2>/dev/null || echo "ls failed quietly"
```

```output
stdout: 0 bytes
stderr: 1 line
ls failed quietly
```

| Syntax | Means |
|---|---|
| `> f` | stdout to a file |
| `2> f` | stderr to a file |
| `&> f` | both to a file |
| `2>&1` | stderr to wherever stdout goes |
| `> /dev/null` | throw it away |

## Command substitution

`$(command)` runs a command and puts its output into the command line:

```bash run
count=$(printf "a\nb\nc\n" | wc -l)
echo "there are $count lines"
echo "lines, upper-cased: $(printf "a\nb\n" | tr a-z A-Z | paste -sd,)"
```

```output
there are 3 lines
lines, upper-cased: A,B
```

## Here-documents

`<<END` feeds the following lines, up to a line containing only `END`, to a command's stdin:

```bash run
cat <<END
Dear user,
your report is ready.
END
```

```output
Dear user,
your report is ready.
```

```quiz
? What does `>>` do?
- Replaces the file
* Appends to the file
- Reads from the file

? What does `cmd 2>/dev/null` do?
* Throws away the command's error messages
- Throws away its normal output
- Runs it in the background

? What does a pipe `a | b` connect?
* a's standard output to b's standard input
- a's error output to b's arguments
- The two commands' files
```

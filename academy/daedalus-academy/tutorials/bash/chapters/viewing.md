# Reading Text Files

```bash run
cd "$(mktemp -d)"
printf "%s\n" one two three four five six seven eight nine ten > numbers.txt

cat numbers.txt | head -3       # first lines
echo "---"
tail -2 numbers.txt             # last lines
echo "---"
wc -l numbers.txt               # count lines
wc -w < numbers.txt             # count words (< hides the file name)
```

```output
one
two
three
---
nine
ten
---
10 numbers.txt
10
```

| Command | Does |
|---|---|
| `cat f` | print a whole file |
| `less f` | page through a file (`/` to search, `q` to quit) |
| `head -n 5 f` | the first 5 lines |
| `tail -n 5 f` | the last 5 lines; `tail -f` follows a growing log |
| `wc -l f` | count lines (`-w` words, `-c` bytes) |
| `diff a b` | show the lines that differ |

## Numbering and comparing

```bash run
cd "$(mktemp -d)"
printf "tea\njam\nhoney\n" > old.txt
printf "tea\nbutter\nhoney\n" > new.txt
cat -n new.txt
diff old.txt new.txt
echo "diff exit code: $?"
```

```output
     1	tea
     2	butter
     3	honey
2c2
< jam
---
> butter
diff exit code: 1
```

`diff` prints `<` for lines only in the first file and `>` for lines only in the second. Its exit code is 1 when the files differ, which scripts can test.

## Lines in the middle

```bash run
cd "$(mktemp -d)"
seq 1 100 > n.txt
sed -n '42,44p' n.txt      # print lines 42 to 44
head -n 50 n.txt | tail -n 1
```

```output
42
43
44
50
```

`seq 1 100` prints the numbers 1 to 100, handy for practice files.

```quiz
? Which command shows the last 10 lines of a log and keeps following it?
- head -f log
* tail -f log
- cat -f log

? What does `wc -l file` count?
* Lines
- Letters
- Words

? Which command lets you scroll and search through a long file?
- cat
* less
- echo
```

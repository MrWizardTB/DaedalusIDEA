# Loops

## for over a list

```bash run
for fruit in apple banana cherry; do
    echo "I like $fruit"
done

for n in {1..5}; do printf "%d " $((n * n)); done
echo
```

```output
I like apple
I like banana
I like cherry
1 4 9 16 25 
```

## for over files

Globs make `for` loops over files easy. Quote `"$f"` so names with spaces work:

```bash run
cd "$(mktemp -d)"
touch "a.txt" "b.txt" "notes 2026.txt" image.png
for f in *.txt; do
    echo "text file: $f"
done
for f in *.txt; do mv "$f" "${f%.txt}.md"; done   # rename every .txt to .md
ls
```

```output
text file: a.txt
text file: b.txt
text file: notes 2026.txt
a.md
b.md
image.png
notes 2026.md
```

## C-style for

```bash run
for (( i = 10; i > 0; i -= 3 )); do
    echo "countdown $i"
done
```

```output
countdown 10
countdown 7
countdown 4
countdown 1
```

## while and until

```bash run
count=1
while (( count <= 3 )); do
    echo "while: $count"
    (( count++ ))
done

n=0
until [[ $n -ge 2 ]]; do
    echo "until: $n"
    (( n++ ))
done
```

```output
while: 1
while: 2
while: 3
until: 0
until: 1
```

## Reading a file line by line

`while read` is the safe way to process lines: `-r` keeps backslashes, and `IFS=` keeps leading spaces:

```bash run
cd "$(mktemp -d)"
printf "Ada,36\nAlan,41\nGrace,85\n" > people.csv
while IFS=, read -r name age; do
    echo "$name is $age"
done < people.csv
```

```output
Ada is 36
Alan is 41
Grace is 85
```

## break and continue

```bash run
for n in {1..10}; do
    (( n % 2 == 0 )) && continue   # skip even numbers
    (( n > 7 )) && break           # stop after 7
    echo -n "$n "
done
echo
```

```output
1 3 5 7 
```

![for, while and until loops](images/loops.svg)

```quiz
? What does `for f in *.txt` loop over?
* Each .txt file in the current directory
- The lines of a file called *.txt
- Numbers 1 to the number of files

? Which loop runs while its condition is FALSE?
- while
* until
- for

? Why use `while IFS= read -r line`?
* To read lines safely, keeping spaces and backslashes
- To read faster
- To read binary files
```

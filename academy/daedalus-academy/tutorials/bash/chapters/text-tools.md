# grep, sed, awk, sort, cut

These classic tools each do one job on lines of text. Combined with pipes, they handle a surprising amount of data work. All the examples use this small file of sales:

```bash run
cat > sales.csv <<'END'
date,region,product,amount
2026-12-01,north,tea,120
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-02,east,tea,60
2026-12-03,south,tea,150
2026-12-03,north,honey,40
END
wc -l sales.csv
```

```output
7 sales.csv
```

## grep: find lines

```bash run
cat > sales.csv <<'END'
date,region,product,amount
2026-12-01,north,tea,120
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-02,east,tea,60
2026-12-03,south,tea,150
2026-12-03,north,honey,40
END
grep tea sales.csv
echo "---"
grep -c north sales.csv          # count matching lines
grep -v ",tea," sales.csv | tail -n +2   # -v: lines that do NOT match; skip the header
echo "---"
grep -E "jam|honey" sales.csv    # -E: extended regular expressions
```

```output
2026-12-01,north,tea,120
2026-12-02,east,tea,60
2026-12-03,south,tea,150
---
3
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-03,north,honey,40
---
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-03,north,honey,40
```

Useful options: `-i` ignore case, `-n` show line numbers, `-r` search folders recursively, `-l` list matching files only.

## cut and sort

```bash run
cat > sales.csv <<'END'
date,region,product,amount
2026-12-01,north,tea,120
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-02,east,tea,60
2026-12-03,south,tea,150
2026-12-03,north,honey,40
END
cut -d, -f2 sales.csv | tail -n +2 | sort | uniq -c
echo "---"
tail -n +2 sales.csv | sort -t, -k4 -n -r | head -2   # by amount, highest first
```

```output
      1 east
      3 north
      2 south
---
2026-12-03,south,tea,150
2026-12-01,north,tea,120
```

`cut -d, -f2` takes field 2 of comma-separated lines. `sort -t, -k4 -n` sorts by field 4 as a number.

## sed: edit lines

`sed` applies edits to each line. Its most common command is `s/old/new/`:

```bash run
cat > sales.csv <<'END'
date,region,product,amount
2026-12-01,north,tea,120
2026-12-01,south,jam,80
END
sed 's/north/NORTH/' sales.csv
echo "---"
sed -n '2p' sales.csv            # print only line 2
sed '1d' sales.csv | sed 's/,/ | /g'   # delete the header; g: every comma
```

```output
date,region,product,amount
2026-12-01,NORTH,tea,120
2026-12-01,south,jam,80
---
2026-12-01,north,tea,120
2026-12-01 | north | tea | 120
2026-12-01 | south | jam | 80
```

`sed -i 's/old/new/g' file` edits a file in place (on macOS: `sed -i '' …`).

## awk: fields and sums

`awk` splits each line into fields (`$1`, `$2`, …) and runs a small program on them. It is ideal for totals:

```bash run
cat > sales.csv <<'END'
date,region,product,amount
2026-12-01,north,tea,120
2026-12-01,south,jam,80
2026-12-02,north,jam,95
2026-12-02,east,tea,60
2026-12-03,south,tea,150
2026-12-03,north,honey,40
END
awk -F, 'NR > 1 { total += $4 } END { print "total:", total }' sales.csv
awk -F, 'NR > 1 { by[$2] += $4 } END { for (r in by) print r, by[r] }' sales.csv | sort
awk -F, 'NR > 1 && $4 >= 100 { print $1, $3 }' sales.csv
```

```output
total: 545
east 60
north 255
south 230
2026-12-01 tea
2026-12-03 tea
```

- `-F,` sets the field separator; `NR` is the line number.
- `pattern { action }` runs the action on lines that match the pattern.
- `END { … }` runs after the last line.

```quiz
? Which command prints the lines that do NOT contain "tea"?
- grep tea
* grep -v tea
- grep -c tea

? What does `cut -d, -f3` do?
* Prints the third comma-separated field of each line
- Deletes the third line
- Prints three characters

? In awk, what is $4?
* The fourth field of the current line
- The fourth line
- A variable called 4
```

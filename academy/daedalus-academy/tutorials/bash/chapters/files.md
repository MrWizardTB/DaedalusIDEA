# Working with Files

```bash run
cd "$(mktemp -d)"
touch empty.txt                  # create an empty file (or update its time)
echo "first draft" > draft.txt   # create a file with content
cp draft.txt backup.txt          # copy
mv draft.txt essay.txt           # rename (move)
mkdir archive
mv backup.txt archive/           # move into a directory
ls -R
```

```output
.:
archive
empty.txt
essay.txt

./archive:
backup.txt
```

| Command | Does |
|---|---|
| `touch f` | create an empty file |
| `cp src dst` | copy (`-r` for directories) |
| `mv src dst` | move or rename |
| `rm f` | delete a file |
| `rm -r dir` | delete a directory and everything in it |
| `rmdir dir` | delete an empty directory |

## Deleting is permanent

`rm` does not use a recycle bin: deleted files are gone. Be especially careful with `rm -r` and with wildcards. `rm -i` asks before each file.

```bash run
cd "$(mktemp -d)"
mkdir -p old/logs
touch old/logs/a.log old/logs/b.log keep.txt
rm -r old
ls
```

```output
keep.txt
```

## Wildcards (globs)

The shell expands patterns into matching file names **before** the command runs:

| Pattern | Matches |
|---|---|
| `*` | any characters |
| `?` | exactly one character |
| `[abc]` | one of the listed characters |
| `{a,b}` | each word in turn (brace expansion, works even without files) |

```bash run
cd "$(mktemp -d)"
touch report1.txt report2.txt reports.txt notes.md image.png
echo *.txt
echo report?.txt
echo *.{md,png}
echo file{1..3}.csv
```

```output
report1.txt report2.txt reports.txt
report1.txt report2.txt reports.txt
notes.md image.png
file1.csv file2.csv file3.csv
```

## Names with spaces

A space separates arguments, so a file name with spaces must be quoted:

```bash run
cd "$(mktemp -d)"
touch "my notes.txt"
ls "my notes.txt"
mv "my notes.txt" my_notes.txt
ls
```

```output
my notes.txt
my_notes.txt
```

```quiz
? What does `mv a.txt b.txt` do?
* Renames a.txt to b.txt
- Copies a.txt to b.txt
- Deletes both files

? Which command deletes a directory with everything in it?
- rmdir dir
* rm -r dir
- del dir

? Who expands `*.txt` into file names?
* The shell, before the command runs
- The command itself
- The file system
```

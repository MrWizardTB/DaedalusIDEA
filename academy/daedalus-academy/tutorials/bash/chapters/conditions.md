# Tests and Conditions

`if` runs a command and checks its **exit status**: 0 means success (true), anything else means failure (false). `[[ … ]]` is a command made for tests.

```bash run
age=20
if [[ $age -ge 18 ]]; then
    echo "adult"
else
    echo "minor"
fi

name="ada"
if [[ $name == "ada" ]]; then echo "hello, Ada"; fi
if [[ $name == a* ]]; then echo "starts with a"; fi
```

```output
adult
hello, Ada
starts with a
```

## Test operators

| Numbers | Strings | Files |
|---|---|---|
| `-eq` equal | `==` equal | `-e f` exists |
| `-ne` not equal | `!=` not equal | `-f f` is a regular file |
| `-lt` `-le` less (or equal) | `<` `>` sort order | `-d f` is a directory |
| `-gt` `-ge` greater (or equal) | `-z s` empty | `-r f` readable |
|  | `-n s` not empty | `-s f` not empty |

Use `(( … ))` for arithmetic comparisons with normal symbols: `(( age >= 18 ))`.

```bash run
cd "$(mktemp -d)"
mkdir data
touch data/config.ini
for path in data data/config.ini data/missing.txt; do
    if [[ -d $path ]]; then
        echo "$path: directory"
    elif [[ -f $path ]]; then
        echo "$path: file"
    else
        echo "$path: not found"
    fi
done
```

```output
data: directory
data/config.ini: file
data/missing.txt: not found
```

## && and ||

`a && b` runs `b` only if `a` succeeded; `a || b` runs `b` only if `a` failed. They are a compact `if`:

```bash run
cd "$(mktemp -d)"
mkdir -p build && echo "build folder ready"
[[ -f settings.json ]] || echo "no settings.json: using defaults"
echo "user: root" | grep -q root && echo "found a root user"
```

```output
build folder ready
no settings.json: using defaults
found a root user
```

## case

`case` matches a value against patterns, which is clearer than a chain of `elif`s:

```bash run
for file in photo.JPG notes.md script.sh archive.tar.gz; do
    case "$file" in
        *.jpg|*.JPG|*.png) kind="image" ;;
        *.md|*.txt)        kind="text" ;;
        *.sh)              kind="script" ;;
        *)                 kind="other" ;;
    esac
    echo "$file → $kind"
done
```

```output
photo.JPG → image
notes.md → text
script.sh → script
archive.tar.gz → other
```

```quiz
? What exit status means success?
* 0
- 1
- Any positive number

? Which test checks that a directory exists?
- [[ -f dir ]]
* [[ -d dir ]]
- [[ -e -dir ]]

? In `make && echo done`, when does echo run?
* Only if make succeeded
- Only if make failed
- Always
```

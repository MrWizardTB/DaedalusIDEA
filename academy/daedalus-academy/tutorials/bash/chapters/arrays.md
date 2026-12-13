# Arrays and String Tricks

## Indexed arrays

```bash run
fruits=(apple banana cherry)
fruits+=(date)                  # append
echo "${fruits[0]}"             # first element
echo "${fruits[@]}"             # all elements
echo "${#fruits[@]} fruits"     # how many
echo "${fruits[@]:1:2}"         # slice: 2 elements from index 1

for f in "${fruits[@]}"; do echo "- $f"; done
```

```output
apple
apple banana cherry date
4 fruits
banana cherry
- apple
- banana
- cherry
- date
```

## Associative arrays

```bash run
declare -A capital
capital[France]=Paris
capital[Japan]=Tokyo
capital[Peru]=Lima

echo "${capital[Japan]}"
for country in $(printf "%s\n" "${!capital[@]}" | sort); do   # ${!arr[@]}: the keys
    echo "$country → ${capital[$country]}"
done
```

```output
Tokyo
France → Paris
Japan → Tokyo
Peru → Lima
```

Associative arrays need Bash 4 or newer (macOS ships Bash 3.2: install a newer one with Homebrew, or use `zsh`).

## String operations

Bash can cut and change strings without calling another program:

```bash run
file="/home/ada/photos/holiday.tar.gz"
echo "${#file}"            # length
echo "${file##*/}"         # remove longest match of */ from the front: the file name
echo "${file%/*}"          # remove shortest match of /* from the end: the folder
echo "${file%%.*}"         # remove everything from the first dot
echo "${file#*.}"          # the extensions
name="hello world"
echo "${name^}" "${name^^}"         # capitalise first letter / all
echo "${name/world/there}"          # replace first match
echo "${name:0:5}"                  # substring
```

```output
31
holiday.tar.gz
/home/ada/photos
/home/ada/photos/holiday
tar.gz
Hello world HELLO WORLD
hello there
hello
```

![${var#…} cuts from the front, ${var%…} from the end](images/expansion.svg)

| Syntax | Removes |
|---|---|
| `${v#pat}` | shortest match from the front |
| `${v##pat}` | longest match from the front |
| `${v%pat}` | shortest match from the end |
| `${v%%pat}` | longest match from the end |

## Splitting a string

```bash run
line="red,green,blue"
IFS=, read -ra colors <<< "$line"
echo "${#colors[@]} colours: ${colors[1]}"
```

```output
3 colours: green
```

`<<<` (a *here-string*) feeds a string to a command's stdin.

```quiz
? What does `${#arr[@]}` give?
* The number of elements in the array
- The last element
- The array's keys

? For file=/a/b/c.txt, what is `${file##*/}`?
* c.txt
- /a/b
- txt

? Which command creates an associative array?
- array -A map
* declare -A map
- map=()
```

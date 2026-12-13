# Writing Robust Scripts

A script is a file of commands. Start it with a **shebang** line that says which interpreter runs it, make it executable, and run it:

```bash
#!/usr/bin/env bash
echo "Hello from a script"
```

```bash
chmod +x hello.sh
./hello.sh
```

## Strict mode

By default, Bash keeps going after a command fails and treats unset variables as empty. Both hide bugs. Start scripts with:

```bash
#!/usr/bin/env bash
set -euo pipefail
```

| Option | Effect |
|---|---|
| `-e` | exit when a command fails |
| `-u` | an unset variable is an error, not an empty string |
| `-o pipefail` | a pipe fails if any part fails, not only the last |

```bash run
set -uo pipefail
if ! (echo "value: $undefined_variable") 2>/dev/null; then
    echo "-u caught an unset variable"
fi

false | true
echo "with pipefail, 'false | true' fails: status $?"
set +o pipefail
false | true
echo "without pipefail it counts as success: status $?"

bash -ec 'false; echo "never printed"' || echo "-e stopped at the first failure"
```

```output
-u caught an unset variable
with pipefail, 'false | true' fails: status 1
without pipefail it counts as success: status 0
-e stopped at the first failure
```

## Arguments and usage

```bash run
backup() {
    if [[ $# -lt 1 ]]; then
        echo "usage: backup SOURCE [DEST]" >&2
        return 64
    fi
    local src="$1" dest="${2:-$1.bak}"
    echo "would copy $src → $dest"
}

backup || echo "exit status $?"
backup notes.txt
backup notes.txt /mnt/usb/notes.txt
```

```output
exit status 64
would copy notes.txt → notes.txt.bak
would copy notes.txt → /mnt/usb/notes.txt
```

## Options with getopts

```bash run
parse() {
    local verbose=0 output="out.txt" OPTIND opt
    while getopts "vo:" opt; do
        case "$opt" in
            v) verbose=1 ;;
            o) output="$OPTARG" ;;
            *) return 2 ;;
        esac
    done
    shift $((OPTIND - 1))
    echo "verbose=$verbose output=$output files=$*"
}

parse a.txt b.txt
parse -v -o report.txt a.txt
```

```output
verbose=0 output=out.txt files=a.txt b.txt
verbose=1 output=report.txt files=a.txt
```

`"vo:"` means: `-v` takes no value, `-o` takes one (the colon).

## Cleaning up with trap

`trap` runs a command when the script exits, however it exits: the place to delete temporary files.

```bash run
work() {
    local tmp
    tmp=$(mktemp)
    trap 'rm -f "$tmp"; echo "cleaned up"' RETURN
    echo "data" > "$tmp"
    echo "working with $(wc -l < "$tmp") line"
}
work
```

```output
working with 1 line
cleaned up
```

In a script, use `trap '…' EXIT` to run cleanup when the whole script ends.

## Checklist

- Start with `#!/usr/bin/env bash` and `set -euo pipefail`.
- Quote every variable: `"$var"`, `"$@"`.
- Print errors to stderr (`>&2`) and exit with a non-zero status.
- Check scripts with **ShellCheck** (`shellcheck script.sh`), which finds most common mistakes.
- When a script grows past a hundred lines or needs real data structures, consider Python.

```quiz
? What does `set -e` do?
* Stops the script when a command fails
- Prints each command before running it
- Exports every variable

? Where should a script print its error messages?
- To stdout
* To stderr, with >&2
- To a file called error

? What is trap … EXIT for?
* Running cleanup when the script ends
- Catching keyboard shortcuts
- Exiting faster
```

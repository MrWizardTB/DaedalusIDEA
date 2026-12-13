# The Shell and Bash

A **shell** is a program that reads the commands you type and runs them. **Bash** is the most widely used shell: it is the default on most Linux systems, it runs most automation and CI scripts, and it works on macOS (where `zsh` is the default but nearly identical for everyday use) and on Windows through WSL or Git Bash.

![You type a command, the shell runs a program, the output comes back](images/shell.svg)

## A command

A command is a program name followed by **arguments**, separated by spaces. Options usually start with `-` (short) or `--` (long):

```bash run
echo "Hello from Bash"
echo -n "no newline, "
echo "then a newline"
printf "%s has %d letters\n" "maze" 4
```

```output
Hello from Bash
no newline, then a newline
maze has 4 letters
```

## Getting help

| Command | Shows |
|---|---|
| `man ls` | the manual page for `ls` (press `q` to quit) |
| `ls --help` | a short summary of options |
| `type cd` | whether a name is a built-in, an alias or a program |
| `which python3` | where a program lives |

```bash run
type echo
type cd
type -t ls
```

```output
echo is a shell builtin
cd is a shell builtin
file
```

## Keyboard shortcuts

| Keys | Does |
|---|---|
| `Tab` | complete a command or file name |
| `↑` / `↓` | previous / next command in history |
| `Ctrl+R` | search the history |
| `Ctrl+C` | stop the running command |
| `Ctrl+L` | clear the screen |

## Try it in this Academy

Each **Try it** runs the example as a small Bash script in its own playground folder, so file commands only touch that folder. The examples create their own files first.

```quiz
? What is a shell?
* A program that reads commands and runs them
- A kind of text editor
- The computer's hardware

? Which key completes a file name?
- Ctrl+C
* Tab
- Esc

? How do you stop a command that is still running?
* Ctrl+C
- Ctrl+Z then q
- Close the window only
```

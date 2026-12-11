# Installing and Running Python

To run Python programs on your own computer you need the Python *interpreter*. This chapter shows how to install it, check that it works, and run a program the two usual ways.

## Installing Python

| System | How to install |
|---|---|
| Windows | Download the installer from python.org and tick **Add python.exe to PATH**. |
| macOS | Install from python.org, or with Homebrew: `brew install python`. |
| Linux | Usually installed already. Otherwise use your package manager, for example `sudo apt install python3`. |

Then open a terminal and check the version:

```bash
python3 --version
```

On Windows the command is usually `python` instead of `python3`. Any version from 3.8 up works with this tutorial.

> In Daedalus Academy, **Try it** uses the Python installed on your computer. If it is missing, the Run console tells you so and can help you install it.

## Two ways to run Python

**1. Run a file.** Save code in a file ending in `.py` and give it to the interpreter:

```bash
python3 hello.py
```

**2. The interactive shell.** Type `python3` with no file name. You get a `>>>` prompt where each line runs as soon as you press Enter, which is handy for quick experiments:

```text
>>> 2 + 3
5
>>> "py" * 3
'pypypy'
```

Type `exit()` to leave the shell.

## Running a program here

Every **Try it** button writes the example to a file in your *playground* project and runs it, just like `python3 main.py` in a terminal. You can edit the file and press Run again.

```python run
import sys

major, minor = sys.version_info[:2]
print(f"Running on Python {major}.{minor}")
```

The example above prints which Python you have, so its output depends on your computer.

## Comments

A `#` starts a comment: Python ignores everything after it on that line. Use comments to explain *why* the code does something.

```python run
# This line is a comment and does nothing.
print("Comments are ignored")  # so is this part
```

```output
Comments are ignored
```

```quiz
? What file extension do Python source files use?
- .pt
* .py
- .pyt

? Which prompt shows that you are inside the interactive Python shell?
- $
* >>>
- C:\>

? What does Python do with text after a `#`?
- Prints it
* Ignores it
- Treats it as a string
```

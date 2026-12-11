# Python Overview

Python is a general-purpose programming language known for code that reads almost like plain English. It was first released by Guido van Rossum in 1991, and today it is used for web servers, data analysis, scientific computing, automation scripts, games, teaching and much more.

## Why learn Python?

- **Readable.** Blocks are marked by indentation, not braces, so programs look tidy by default.
- **Batteries included.** The standard library covers files, dates, maths, networking, JSON, testing and more, with no extra installs.
- **Interpreted.** You run a `.py` file directly; there is no separate compile step to wait for.
- **Dynamically typed.** A variable can hold any kind of value, and Python checks types while the program runs.
- **Everywhere.** Python runs on Linux, macOS and Windows, and many tools have Python interfaces.

## Your first program

Every tutorial on this site starts the same way: a program that prints a greeting. Press **Try it** to open the example in the editor and run it.

```python run
print("Hello, Python!")
```

```output
Hello, Python!
```

`print()` is a built-in *function*: it writes its arguments to the screen, followed by a new line. Text in quotes is a *string*.

## How this tutorial works

Each chapter explains one idea, shows short examples, and ends with a few questions to check your understanding.

- Code boxes marked **Try it** run in the editor beside the page. Change them and run them again: the best way to learn is to experiment.
- The **Output** box under an example shows exactly what it prints.
- Your progress is saved: the library home has a **Continue** button that takes you back to the last chapter you read.

> You do not need any programming experience to follow this tutorial. If you already know another language, skim the first chapters and slow down at the data structures.

## A taste of what is coming

Here is a slightly longer program. Do not worry about the details yet; by the end of the *Control Flow* section every line will be familiar.

```python run
languages = ["Python", "Rust", "Go"]

for position, name in enumerate(languages, start=1):
    print(position, name, "has", len(name), "letters")
```

```output
1 Python has 6 letters
2 Rust has 4 letters
3 Go has 2 letters
```

```quiz
? Who created Python?
- Dennis Ritchie
* Guido van Rossum
- James Gosling
> Guido van Rossum released the first version in 1991.

? How does Python mark a block of code, such as the body of a loop?
- With curly braces `{ }`
- With `begin` and `end`
* With indentation
> Lines indented by the same amount belong to the same block.

? What does `print("Hi")` do?
* Writes Hi on the screen followed by a new line
- Sends Hi to the printer
- Stores Hi in a variable called print
```

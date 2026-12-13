# C# Overview

**C#** (pronounced "C sharp") is a modern, general-purpose language created at Microsoft in 2000 and now developed in the open. It runs on **.NET**, a free, cross-platform runtime for Windows, macOS and Linux. C# is used for web back ends (ASP.NET Core), desktop apps, games (Unity, Godot), cloud services and tools.

![C# compiles to IL, which the .NET runtime turns into machine code](images/pipeline.svg)

## Hello, world

Modern C# needs no boilerplate for a small program: statements at the top level of a file run in order.

```csharp run
Console.WriteLine("Hello, world!");

string name = "Ada";
int year = 1843;
Console.WriteLine($"{name} published her notes in {year}.");
```

```output
Hello, world!
Ada published her notes in 1843.
```

`$"..."` is an **interpolated string**: expressions in `{ }` are evaluated and inserted.

## How C# runs

1. The C# compiler turns your source into **IL** (intermediate language).
2. When the program runs, the .NET runtime compiles IL into machine code for your CPU (*just-in-time* compilation).
3. The runtime also manages memory with a **garbage collector**, so you never free memory yourself.

## Setting up

Install the **.NET SDK** (dotnet.microsoft.com). Then:

```bash
dotnet --version          # check the install
dotnet run hello.cs       # .NET 10+: run a single file
dotnet new console -o MyApp && cd MyApp && dotnet run   # a full project
```

**Try it** in this Academy runs `dotnet run` on a single file, so you need the .NET 10 SDK or newer on your PATH.

## What C# looks like

- Statements end with `;`, blocks use `{ }`.
- It is **statically typed**: every variable has a type checked at compile time, though `var` lets the compiler infer it.
- Names: `PascalCase` for types, methods and properties; `camelCase` for local variables and parameters.

```quiz
? What does the C# compiler produce?
* IL (intermediate language) that the .NET runtime runs
- Python bytecode
- JavaScript

? What does $"Hi {name}" do?
* Inserts the value of name into the string
- Prints a dollar sign
- Declares a variable called name

? Who frees memory in a C# program?
- You, with free()
* The .NET garbage collector
- The operating system when you call Dispose on everything
```

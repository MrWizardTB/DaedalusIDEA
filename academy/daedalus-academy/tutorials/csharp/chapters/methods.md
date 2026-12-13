# Methods

A **method** is a named block of code that takes parameters and may return a value. In a top-level program you can declare methods (local functions) right in the file.

```csharp run
int Add(int a, int b)
{
    return a + b;
}

double Average(int[] values) => values.Length == 0 ? 0 : (double)values.Sum() / values.Length;

void Greet(string name, string greeting = "Hello")   // optional parameter
{
    Console.WriteLine($"{greeting}, {name}!");
}

Console.WriteLine(Add(2, 3));
Console.WriteLine(Average(new[] { 2, 4, 9 }));
Greet("Ada");
Greet("Alan", greeting: "Welcome");                   // named argument
```

```output
5
5
Hello, Ada!
Welcome, Alan!
```

`=>` defines an **expression-bodied** method: a one-expression body without braces and `return`.

## Overloading

Several methods in a class can share a name if their parameter types differ. (Local functions cannot be overloaded, so these live in a class, declared after the top-level statements.)

```csharp run
Console.WriteLine(Text.Describe(7));
Console.WriteLine(Text.Describe("maze"));
Console.WriteLine(Text.Describe(new[] { 1, 2, 3 }));

static class Text
{
    public static string Describe(int n) => $"the number {n}";
    public static string Describe(string s) => $"the text \"{s}\"";
    public static string Describe(int[] a) => $"an array of {a.Length}";
}
```

```output
the number 7
the text "maze"
an array of 3
```

## out, ref and tuples

C# passes arguments **by value** by default. `ref` passes a variable by reference, and `out` lets a method return extra values. A **tuple** is often clearer:

```csharp run
void DoubleIt(ref int x) => x *= 2;

(int Min, int Max) MinMax(int[] values) => (values.Min(), values.Max());

int n = 21;
DoubleIt(ref n);
Console.WriteLine(n);

var (lo, hi) = MinMax(new[] { 8, 3, 12, 5 });
Console.WriteLine($"{lo}..{hi}");

var result = MinMax(new[] { 4, 9 });
Console.WriteLine(result.Max);
```

```output
42
3..12
9
```

## params and recursion

```csharp run
int Sum(params int[] numbers) => numbers.Sum();

long Factorial(int n) => n <= 1 ? 1 : n * Factorial(n - 1);

Console.WriteLine(Sum());
Console.WriteLine(Sum(1, 2, 3, 4));
Console.WriteLine(Factorial(20));
```

```output
0
10
2432902008176640000
```

`params` accepts any number of arguments as an array.

```quiz
? What does => define in `int Square(int x) => x * x;`?
* An expression-bodied method
- A lambda that is never called
- A comparison

? What is overloading?
* Several methods with the same name but different parameters
- Calling a method too often
- A method that calls itself

? What does `var (lo, hi) = MinMax(...)` do?
* Deconstructs the returned tuple into two variables
- Creates an array
- Calls MinMax twice
```

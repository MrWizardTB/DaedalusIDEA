# Variables and Types

```csharp run
int age = 36;                 // whole numbers (32-bit)
long population = 8_100_000_000L;
double price = 9.5;           // 64-bit floating point
decimal balance = 1234.50m;   // exact decimals, for money
bool active = true;
char grade = 'A';
string name = "Ada";

Console.WriteLine($"{name} {age} {active} {grade}");
Console.WriteLine($"{price} {balance}");
Console.WriteLine(population);
Console.WriteLine(int.MaxValue);
```

```output
Ada 36 True A
9.5 1234.50
8100000000
2147483647
```

`bool` values print as `True` and `False`.

## var

`var` lets the compiler infer the type from the value. The variable is still statically typed:

```csharp run
var count = 10;          // int
var title = "Labyrinth"; // string
var ratio = 3 / 4;       // int division!
var exact = 3.0 / 4;     // double

Console.WriteLine(count.GetType().Name);
Console.WriteLine(title.GetType().Name);
Console.WriteLine(ratio);
Console.WriteLine(exact == 0.75);
```

```output
Int32
String
0
True
```

Dividing two `int`s gives an `int`: `3 / 4` is `0`. Make one side a `double` to get a fraction.

## Constants and conversions

```csharp run
const int MaxPlayers = 4;

int whole = (int)7.9;               // explicit cast: truncates
double widened = MaxPlayers;        // implicit: no information lost
int parsed = int.Parse("42");
bool ok = int.TryParse("forty", out int value);

Console.WriteLine(whole);
Console.WriteLine(widened + 0.5 > MaxPlayers);
Console.WriteLine(parsed + 1);
Console.WriteLine($"{ok} {value}");
```

```output
7
True
43
False 0
```

`TryParse` returns `false` instead of throwing when the text is not a number, a pattern you will use for user input.

## Value types and reference types

![A value type holds its data; a reference type holds an arrow to an object](images/value-reference.svg)

`int`, `double`, `bool`, `char` and `struct`s are **value types**: assigning copies the value. Classes, arrays and `string` are **reference types**: assigning copies the reference, so both variables see the same object.

```csharp run
int a = 1;
int b = a;
b = 2;
Console.WriteLine($"{a} {b}");

int[] x = { 1, 2, 3 };
int[] y = x;            // same array
y[0] = 99;
Console.WriteLine(x[0]);
```

```output
1 2
99
```

```quiz
? What is 7 / 2 in C# when both are int?
* 3
- 3.5
- 4

? Which type should hold money?
- double
* decimal
- float

? What does int.TryParse return for "forty"?
* false, without throwing
- An exception
- 40
```

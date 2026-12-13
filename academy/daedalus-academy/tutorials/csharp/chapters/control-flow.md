# Conditions, switch and Loops

## if and else

```csharp run
int temperature = 23;

if (temperature > 30)
{
    Console.WriteLine("hot");
}
else if (temperature > 15)
{
    Console.WriteLine("mild");
}
else
{
    Console.WriteLine("cold");
}

string label = temperature >= 20 ? "t-shirt" : "jumper";   // conditional operator
Console.WriteLine(label);
```

```output
mild
t-shirt
```

Logical operators: `&&` (and), `||` (or), `!` (not). Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`.

## switch expressions

A **switch expression** maps a value to a result, with patterns:

```csharp run
string Describe(int score) => score switch
{
    >= 90 => "excellent",
    >= 70 => "good",
    >= 50 => "pass",
    < 0 => "invalid",
    _ => "fail",          // _ matches anything else
};

foreach (int s in new[] { 95, 72, 50, 10, -3 })
{
    Console.WriteLine($"{s}: {Describe(s)}");
}
```

```output
95: excellent
72: good
50: pass
10: fail
-3: invalid
```

![A switch expression tries each pattern in order](images/switch.svg)

## Loops

```csharp run
for (int i = 0; i < 3; i++)
{
    Console.Write($"{i} ");
}
Console.WriteLine();

int n = 1;
while (n < 100)
{
    n *= 3;
}
Console.WriteLine(n);

foreach (char c in "maze")
{
    Console.Write(char.ToUpper(c));
}
Console.WriteLine();

do
{
    n -= 50;
} while (n > 100);
Console.WriteLine(n);
```

```output
0 1 2 
243
MAZE
93
```

`do … while` always runs its body at least once.

## break and continue

```csharp run
for (int i = 1; i <= 10; i++)
{
    if (i % 2 == 0) continue;   // skip even numbers
    if (i > 7) break;           // stop the loop
    Console.Write(i + " ");
}
Console.WriteLine();
```

```output
1 3 5 7 
```

```quiz
? What does _ mean in a switch expression?
* Any value not matched by an earlier arm
- An empty string
- A compile error

? How many times does a do…while body run at least?
- Zero
* Once
- Twice

? Which operator means "and"?
- &
* &&
- and
```

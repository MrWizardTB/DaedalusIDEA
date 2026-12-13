# Null Safety

`null` means "no object". Using a member of a `null` reference throws `NullReferenceException`, historically the most common bug in C# programs. With **nullable reference types** (on by default in new projects), the compiler tracks which variables may be `null`.

```csharp run
string name = "Ada";        // never null
string? nickname = null;    // may be null: note the ?

Console.WriteLine(name.Length);
Console.WriteLine(nickname?.Length);          // ?. gives null instead of throwing
Console.WriteLine(nickname ?? "(none)");      // ?? supplies a default
Console.WriteLine((nickname?.Length ?? 0) + 1);
```

```output
3

(none)
1
```

`Console.WriteLine(null)` prints an empty line.

![?. stops at null; ?? supplies the fallback](images/null.svg)

## Warnings, not crashes

```csharp
string? input = Console.ReadLine();
Console.WriteLine(input.Length);   // warning CS8602: dereference of a possibly null reference
```

The compiler warns where a `null` could slip through. Fix it by checking first:

```csharp run
string Describe(string? text)
{
    if (text is null)
    {
        return "nothing";
    }
    return $"{text.Length} characters";   // the compiler knows text is not null here
}

Console.WriteLine(Describe(null));
Console.WriteLine(Describe("labyrinth"));
```

```output
nothing
9 characters
```

## Nullable value types

Value types such as `int` cannot be `null` unless you write `int?`:

```csharp run
int? age = null;
Console.WriteLine(age.HasValue);
age = 36;
Console.WriteLine(age.Value + 1);

int?[] readings = { 12, null, 15 };
int total = 0;
foreach (var r in readings)
{
    total += r ?? 0;
}
Console.WriteLine(total);

string? setting = null;
setting ??= "default";    // assign only if null
Console.WriteLine(setting);
```

```output
False
37
27
default
```

## Pattern checks

```csharp run
object?[] things = { 42, "maze", null, 3.5 };
foreach (var t in things)
{
    string d = t switch
    {
        null => "null",
        int i => $"int {i}",
        string s => $"string of {s.Length}",
        _ => "something else",
    };
    Console.WriteLine(d);
}
```

```output
int 42
string of 4
null
something else
```

```quiz
? What does string? mean?
* A string that may be null
- An optional parameter
- A string of unknown length

? What does a?.B give when a is null?
* null
- An exception
- An empty string

? What does x ??= y do?
* Assigns y to x only if x is null
- Compares x and y
- Always assigns y
```

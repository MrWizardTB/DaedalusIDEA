# Strings

A `string` is an immutable sequence of characters. Methods that seem to change it return a new string.

```csharp run
string s = "  Labyrinth Tile  ";
string t = s.Trim();

Console.WriteLine($"[{t}]");
Console.WriteLine(t.Length);
Console.WriteLine(t.ToUpper());
Console.WriteLine(t.Contains("Tile"));
Console.WriteLine(t.Replace("Tile", "Mark"));
Console.WriteLine(t.Substring(0, 9));
Console.WriteLine(t[0]);
```

```output
[Labyrinth Tile]
14
LABYRINTH TILE
True
Labyrinth Mark
Labyrinth
L
```

## Splitting and joining

```csharp run
string csv = "red,green,blue";
string[] parts = csv.Split(',');

Console.WriteLine(parts.Length);
Console.WriteLine(string.Join(" | ", parts));
Console.WriteLine(parts[^1]);              // ^1: the last element
Console.WriteLine("ada lovelace".Split(' ')[1]);
```

```output
3
red | green | blue
blue
lovelace
```

## Formatting

Interpolated strings accept alignment and format specifiers after the expression:

```csharp run
string item = "tea";
int qty = 3;
int cents = 1250;

Console.WriteLine($"|{item,-6}|{qty,4}|");
Console.WriteLine($"{qty:D3}");
Console.WriteLine($"{cents / 100}.{cents % 100:D2}");
Console.WriteLine($"{255:X}");
```

```output
|tea   |   3|
003
12.50
FF
```

`,-6` left-aligns in 6 characters, `,4` right-aligns in 4, `D3` pads an integer with zeros, `X` is hexadecimal. Number formats like `{price:F2}` follow the user's culture (a comma in some countries); use `CultureInfo.InvariantCulture` when output must not change.

## Verbatim and raw strings

```csharp run
string path = @"C:\Users\ada\notes.txt";      // @: backslashes are literal
string json = """
    { "name": "Ada", "year": 1843 }
    """;                                       // raw string: quotes need no escaping

Console.WriteLine(path);
Console.WriteLine(json);
```

```output
C:\Users\ada\notes.txt
{ "name": "Ada", "year": 1843 }
```

## Building strings

Because strings are immutable, adding to one in a loop creates many copies. Use `StringBuilder`:

```csharp run
using System.Text;

var sb = new StringBuilder();
for (int i = 1; i <= 5; i++)
{
    sb.Append(i).Append(i < 5 ? "-" : "");
}
Console.WriteLine(sb.ToString());
```

```output
1-2-3-4-5
```

```quiz
? What does "abc".ToUpper() do to the original string?
* Nothing; it returns a new string
- Changes it to ABC
- Throws an exception

? What is parts[^1]?
* The last element
- The first element
- An error

? Why use StringBuilder in a loop?
* Strings are immutable, so repeated + creates many copies
- string has no + operator
- StringBuilder sorts the text
```

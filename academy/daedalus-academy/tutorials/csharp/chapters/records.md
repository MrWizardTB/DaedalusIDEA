# Records, Structs and Enums

## Records

A **record** is a type for data. In one line you get properties, a readable `ToString`, and **value equality**: two records with the same data are equal.

```csharp run
var a = new Point(3, 4);
var b = new Point(3, 4);
var c = a with { Y = 10 };        // a copy with one property changed

Console.WriteLine(a);
Console.WriteLine(a == b);
Console.WriteLine(c);
var (x, y) = c;                   // records deconstruct
Console.WriteLine(x + y);

record Point(int X, int Y);
```

```output
Point { X = 3, Y = 4 }
True
Point { X = 3, Y = 10 }
13
```

A `class` compares by **reference** (are these the same object?); a `record` compares by **value** (do they hold the same data?).

![Classes compare identity; records compare data](images/records.svg)

## Structs

A **struct** is a value type: it is copied on assignment and usually lives inline, without a separate heap object. Use structs for small, immutable values:

```csharp run
var p1 = new Money(5, "EUR");
var p2 = p1;                       // a full copy
Console.WriteLine(p1 == p2);
Console.WriteLine(p1 + new Money(7, "EUR"));

readonly record struct Money(decimal Amount, string Currency)
{
    public static Money operator +(Money a, Money b) =>
        a.Currency == b.Currency
            ? new Money(a.Amount + b.Amount, a.Currency)
            : throw new InvalidOperationException("currency mismatch");

    public override string ToString() => $"{Amount} {Currency}";
}
```

```output
True
12 EUR
```

`readonly record struct` combines all three ideas: a value type, immutable, with value equality.

## Enums

An **enum** is a set of named constants:

```csharp run
var today = Day.Saturday;
Console.WriteLine(today);
Console.WriteLine((int)today);
Console.WriteLine(IsWeekend(today));
Console.WriteLine(Enum.Parse<Day>("Monday") < Day.Friday);

var perms = Permission.Read | Permission.Write;
Console.WriteLine(perms);
Console.WriteLine(perms.HasFlag(Permission.Execute));

bool IsWeekend(Day d) => d is Day.Saturday or Day.Sunday;

enum Day { Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday }

[Flags]
enum Permission { None = 0, Read = 1, Write = 2, Execute = 4 }
```

```output
Saturday
5
True
True
Read, Write
False
```

`[Flags]` enums combine values with `|`, each one a separate bit.

```quiz
? When are two records equal?
* When all their properties are equal
- Only when they are the same object
- Never

? What does `a with { Y = 10 }` do?
* Creates a copy of a with Y changed
- Changes a in place
- Compares a and Y

? What happens when you assign one struct variable to another?
* The value is copied
- Both refer to the same object
- It is not allowed
```

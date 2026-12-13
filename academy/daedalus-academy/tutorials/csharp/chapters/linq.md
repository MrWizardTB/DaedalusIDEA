# LINQ

**LINQ** (Language-Integrated Query) adds query methods to every collection: filter, transform, sort, group and aggregate data in a few readable lines.

```csharp run
int[] numbers = { 5, 3, 8, 1, 9, 2, 7 };

var evens = numbers.Where(n => n % 2 == 0);
var squares = numbers.Select(n => n * n);
var sorted = numbers.OrderBy(n => n);

Console.WriteLine(string.Join(", ", evens));
Console.WriteLine(string.Join(", ", squares));
Console.WriteLine(string.Join(", ", sorted));
Console.WriteLine($"{numbers.Sum()} {numbers.Max()} {numbers.Count(n => n > 4)}");
```

```output
8, 2
25, 9, 64, 1, 81, 4, 49
1, 2, 3, 5, 7, 8, 9
35 9 4
```

`n => n % 2 == 0` is a **lambda**: a small inline function.

![A LINQ query is a pipeline of steps](images/linq.svg)

## Working with objects

```csharp run
var books = new[]
{
    new Book("Dune", "Herbert", 1965, 412),
    new Book("Emma", "Austen", 1815, 474),
    new Book("Persuasion", "Austen", 1817, 249),
    new Book("Neuromancer", "Gibson", 1984, 271),
};

var modern = books
    .Where(b => b.Year > 1900)
    .OrderBy(b => b.Title)
    .Select(b => $"{b.Title} ({b.Year})");
Console.WriteLine(string.Join("; ", modern));

foreach (var g in books.GroupBy(b => b.Author).OrderBy(g => g.Key))
{
    Console.WriteLine($"{g.Key}: {g.Count()} book(s), {g.Sum(b => b.Pages)} pages");
}

Console.WriteLine(books.First(b => b.Author == "Austen").Title);
Console.WriteLine(books.Any(b => b.Pages > 450));
Console.WriteLine(books.MaxBy(b => b.Pages)!.Title);

record Book(string Title, string Author, int Year, int Pages);
```

```output
Dune (1965); Neuromancer (1984)
Austen: 2 book(s), 723 pages
Gibson: 1 book(s), 271 pages
Herbert: 1 book(s), 412 pages
Emma
True
Emma
```

## Common operators

| Operator | Does |
|---|---|
| `Where` | keep items matching a condition |
| `Select` | transform each item |
| `OrderBy`, `ThenBy`, `OrderByDescending` | sort |
| `GroupBy` | group items by a key |
| `First`, `FirstOrDefault`, `Single` | one item |
| `Any`, `All`, `Count` | ask questions |
| `Sum`, `Average`, `Min`, `Max`, `MinBy`, `MaxBy` | aggregate |
| `Take`, `Skip`, `Distinct`, `Zip`, `Chunk` | reshape |
| `ToList`, `ToArray`, `ToDictionary` | materialise the result |

## Deferred execution

A LINQ query does not run when you define it, only when you **enumerate** it. Call `ToList()` to run it once and keep the results:

```csharp run
var source = new List<int> { 1, 2, 3 };
var doubled = source.Select(x => x * 2);     // nothing runs yet
source.Add(4);
Console.WriteLine(string.Join(", ", doubled));   // runs now, sees 4

var snapshot = source.Select(x => x * 2).ToList();
source.Add(5);
Console.WriteLine(snapshot.Count);
```

```output
2, 4, 6, 8
4
```

## Query syntax

LINQ also has an SQL-like syntax that compiles to the same method calls:

```csharp run
string[] words = { "maze", "thread", "minotaur", "wing", "labyrinth" };
var query =
    from w in words
    where w.Length > 4
    orderby w.Length descending
    select w.ToUpper();
Console.WriteLine(string.Join(" ", query));
```

```output
LABYRINTH MINOTAUR THREAD
```

```quiz
? What does Select do?
* Transforms each item
- Keeps only some items
- Sorts the items

? When does a LINQ query actually run?
* When its results are enumerated, for example by foreach or ToList
- When it is declared
- Never, it is only a description

? Which operator keeps the items that match a condition?
* Where
- Any
- First
```

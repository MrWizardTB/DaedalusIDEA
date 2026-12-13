# Arrays, Lists and Dictionaries

## Arrays

An array has a fixed length set when it is created:

```csharp run
int[] scores = { 90, 72, 85 };
string[] names = new string[3];   // three nulls
names[0] = "Ada";

Console.WriteLine(scores.Length);
Console.WriteLine(scores[^1]);            // last element
Console.WriteLine(string.Join(", ", scores[0..2]));   // a range: index 0 and 1
Array.Sort(scores);
Console.WriteLine(string.Join(", ", scores));
```

```output
3
85
90, 72
72, 85, 90
```

## List<T>

`List<T>` grows as needed; it is the collection you will use most:

```csharp run
var fruits = new List<string> { "apple", "banana" };
fruits.Add("cherry");
fruits.Insert(0, "apricot");
fruits.Remove("banana");

Console.WriteLine(fruits.Count);
Console.WriteLine(string.Join(", ", fruits));
Console.WriteLine(fruits.Contains("cherry"));
Console.WriteLine(fruits.IndexOf("cherry"));

foreach (var f in fruits)
{
    Console.Write(f[0]);
}
Console.WriteLine();
```

```output
3
apricot, apple, cherry
True
2
aac
```

Collection expressions (C# 12) create any collection with brackets: `List<int> evens = [2, 4, 6];`.

## Dictionary<TKey, TValue>

A dictionary maps keys to values with fast lookup:

```csharp run
var stock = new Dictionary<string, int>
{
    ["tea"] = 4,
    ["jam"] = 0,
};
stock["honey"] = 7;          // add or replace
stock["tea"] += 2;

foreach (var (item, qty) in stock)
{
    Console.WriteLine($"{item}: {qty}");
}

Console.WriteLine(stock.ContainsKey("bread"));
if (stock.TryGetValue("honey", out int honey))
{
    Console.WriteLine($"honey: {honey}");
}
Console.WriteLine(stock.GetValueOrDefault("bread", -1));
```

```output
tea: 6
jam: 0
honey: 7
False
honey: 7
-1
```

Reading a missing key with `stock["bread"]` throws `KeyNotFoundException`; use `TryGetValue` or `GetValueOrDefault` when a key may be absent.

![Which collection to choose](images/collections.svg)

## HashSet, Queue and Stack

```csharp run
var seen = new HashSet<string> { "red", "green" };
Console.WriteLine(seen.Add("red"));     // false: already there
Console.WriteLine(seen.Add("blue"));
Console.WriteLine(seen.Count);

var queue = new Queue<string>();
queue.Enqueue("first");
queue.Enqueue("second");
Console.WriteLine(queue.Dequeue());

var stack = new Stack<int>();
stack.Push(1);
stack.Push(2);
Console.WriteLine(stack.Pop());
```

```output
False
True
3
first
2
```

| Type | Use when you need |
|---|---|
| `T[]` | a fixed number of items |
| `List<T>` | an ordered, growable list |
| `Dictionary<K, V>` | lookup by key |
| `HashSet<T>` | unique items, fast `Contains` |
| `Queue<T>` / `Stack<T>` | first-in-first-out / last-in-first-out |

```quiz
? What does scores[0..2] contain?
* The elements at index 0 and 1
- The elements at index 0, 1 and 2
- Two copies of the array

? What happens when you read dict["missing"]?
* A KeyNotFoundException is thrown
- It returns 0
- It returns null

? What does HashSet.Add return for a value already in the set?
* false
- true
- It throws
```

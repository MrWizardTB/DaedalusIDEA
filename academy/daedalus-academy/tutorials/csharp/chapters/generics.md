# Generics and Delegates

## Generic methods and classes

**Generics** let one piece of code work with many types while staying type-safe. `List<T>` and `Dictionary<TKey, TValue>` are generic; you can write your own:

```csharp run
T Largest<T>(T[] items) where T : IComparable<T>
{
    T best = items[0];
    foreach (var item in items)
    {
        if (item.CompareTo(best) > 0) best = item;
    }
    return best;
}

Console.WriteLine(Largest(new[] { 3, 9, 4 }));
Console.WriteLine(Largest(new[] { "pear", "apple", "plum" }));

var box = new Box<string>("gift");
Console.WriteLine(box.Map(s => s.Length).Value);

class Box<T>(T value)
{
    public T Value => value;
    public Box<TResult> Map<TResult>(Func<T, TResult> f) => new(f(value));
}
```

```output
9
plum
4
```

`where T : IComparable<T>` is a **constraint**: it promises the compiler that `T` has a `CompareTo` method.

## Delegates, Func and Action

A **delegate** is a type for a method. The built-in ones cover almost every case:

| Type | A method that… |
|---|---|
| `Action` | takes no arguments, returns nothing |
| `Action<T>` | takes a `T`, returns nothing |
| `Func<TResult>` | returns a `TResult` |
| `Func<T, TResult>` | takes a `T`, returns a `TResult` |
| `Predicate<T>` | takes a `T`, returns `bool` |

```csharp run
Func<int, int> square = x => x * x;
Func<int, int, int> add = (a, b) => a + b;
Action<string> shout = s => Console.WriteLine(s.ToUpper() + "!");

Console.WriteLine(square(7));
Console.WriteLine(add(2, 3));
shout("hello");

Func<int, int> Compose(Func<int, int> f, Func<int, int> g) => x => g(f(x));
var squareThenAddOne = Compose(square, x => x + 1);
Console.WriteLine(squareThenAddOne(4));
```

```output
49
5
HELLO!
17
```

## Closures

A lambda can **capture** variables from its surroundings. It keeps them alive as long as the lambda exists:

```csharp run
Func<int> MakeCounter()
{
    int count = 0;
    return () => ++count;
}

var next = MakeCounter();
Console.WriteLine(next());
Console.WriteLine(next());
var other = MakeCounter();
Console.WriteLine(other());
```

```output
1
2
1
```

![The lambda keeps its own captured count alive](images/closure.svg)

## Events

An **event** lets objects subscribe to notifications, built on delegates:

```csharp run
var button = new Button();
button.Clicked += () => Console.WriteLine("saving…");
button.Clicked += () => Console.WriteLine("saved");
button.Click();

class Button
{
    public event Action? Clicked;
    public void Click() => Clicked?.Invoke();
}
```

```output
saving…
saved
```

```quiz
? What does `where T : IComparable<T>` do?
* Constrains T to types that can be compared
- Makes T optional
- Converts T to a comparable type

? Which delegate type fits a method that takes an int and returns a bool?
* Func<int, bool>
- Action<int, bool>
- Func<bool, int>

? Why does each counter from MakeCounter count separately?
* Each lambda captures its own count variable
- count is static
- Lambdas cannot share variables
```

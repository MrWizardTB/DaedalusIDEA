# Exceptions

When something goes wrong at run time, C# **throws** an exception. If nothing **catches** it, the program stops with an error message.

```csharp run
int[] numbers = { 1, 2, 3 };

try
{
    Console.WriteLine(numbers[5]);
}
catch (IndexOutOfRangeException)
{
    Console.WriteLine("no element at index 5");
}

try
{
    int n = int.Parse("forty");
}
catch (FormatException e)
{
    Console.WriteLine($"bad number: {e.GetType().Name}");
}
finally
{
    Console.WriteLine("finally always runs");
}
```

```output
no element at index 5
bad number: FormatException
finally always runs
```

![An exception travels up the call stack to the nearest matching catch](images/exceptions.svg)

## Throwing

Throw an exception when a method cannot do what it promises:

```csharp run
decimal Withdraw(decimal balance, decimal amount)
{
    ArgumentOutOfRangeException.ThrowIfNegativeOrZero(amount);
    if (amount > balance)
    {
        throw new InvalidOperationException($"cannot withdraw {amount}, balance is {balance}");
    }
    return balance - amount;
}

Console.WriteLine(Withdraw(100, 30));
try
{
    Withdraw(100, 500);
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.Message);
}
try
{
    Withdraw(100, -5);
}
catch (ArgumentOutOfRangeException)
{
    Console.WriteLine("amount must be positive");
}
```

```output
70
cannot withdraw 500, balance is 100
amount must be positive
```

## Custom exceptions and filters

```csharp run
try
{
    throw new OrderException("ORD-7", "out of stock");
}
catch (OrderException e) when (e.OrderId.StartsWith("ORD"))
{
    Console.WriteLine($"{e.OrderId}: {e.Message}");
}

class OrderException(string orderId, string message) : Exception(message)
{
    public string OrderId { get; } = orderId;
}
```

```output
ORD-7: out of stock
```

`when` adds a condition to a `catch`. The class uses a **primary constructor** (C# 12): its parameters are available in the whole class body.

## using: guaranteed clean-up

Objects that hold resources (files, connections) implement `IDisposable`. A `using` statement disposes them when its block ends, even if an exception is thrown (`using var r = …;` without braces disposes at the end of the enclosing scope):

```csharp run
using (var r = new Resource("db"))
{
    Console.WriteLine("working");
}
Console.WriteLine("after");

class Resource : IDisposable
{
    private readonly string _name;
    public Resource(string name) { _name = name; Console.WriteLine($"open {name}"); }
    public void Dispose() => Console.WriteLine($"close {_name}");
}
```

```output
open db
working
close db
after
```

## Guidelines

- Catch only exceptions you can handle; let the others propagate.
- Never catch `Exception` just to hide it.
- Use `TryParse`-style methods for expected failures, exceptions for unexpected ones.

```quiz
? When does a finally block run?
* Always, whether or not an exception occurred
- Only when an exception occurred
- Only when no exception occurred

? What does `catch (E e) when (condition)` do?
* Catches E only if the condition is true
- Catches every exception
- Runs the condition after the catch

? What does a using block guarantee?
* Dispose is called at the end, even after an exception
- The code runs faster
- No exception can be thrown
```

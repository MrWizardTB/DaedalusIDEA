# async and await

Slow operations (network, files, databases) should not block the program while it waits. C# models them as **tasks**: a `Task<T>` is a `T` that will be ready later. `await` pauses the current method until the task finishes, without blocking the thread.

```csharp run
Console.WriteLine("ordering");
string tea = await BrewAsync("tea", 200);
Console.WriteLine(tea);

async Task<string> BrewAsync(string drink, int ms)
{
    await Task.Delay(ms);        // wait without blocking a thread
    return $"{drink} is ready";
}
```

```output
ordering
tea is ready
```

Top-level programs can use `await` directly. By convention, asynchronous methods end in `Async`.

![Awaiting in sequence versus starting tasks together](images/tasks.svg)

## Running tasks concurrently

`await` one task after another runs them in sequence. Start them first, then `await Task.WhenAll` to run them at the same time:

```csharp run
using System.Diagnostics;

var watch = Stopwatch.StartNew();
Task<int> a = WorkAsync(1, 300);
Task<int> b = WorkAsync(2, 300);
Task<int> c = WorkAsync(3, 300);
int[] results = await Task.WhenAll(a, b, c);

Console.WriteLine(string.Join(", ", results));
Console.WriteLine(watch.ElapsedMilliseconds < 800 ? "ran together" : "ran one by one");

async Task<int> WorkAsync(int id, int ms)
{
    await Task.Delay(ms);
    return id * 10;
}
```

```output
10, 20, 30
ran together
```

## Errors and cancellation

An exception inside an async method is thrown at the `await`. A `CancellationToken` lets the caller stop work it no longer needs:

```csharp run
try
{
    await FailAsync();
}
catch (InvalidOperationException e)
{
    Console.WriteLine($"caught: {e.Message}");
}

using var cts = new CancellationTokenSource(TimeSpan.FromMilliseconds(100));
try
{
    await Task.Delay(5000, cts.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine("cancelled after 100 ms");
}

async Task FailAsync()
{
    await Task.Yield();
    throw new InvalidOperationException("server said no");
}
```

```output
caught: server said no
cancelled after 100 ms
```

## Rules of thumb

- Use `async`/`await` all the way up; avoid `.Result` and `.Wait()`, which block and can deadlock.
- Return `Task` or `Task<T>` from async methods; `async void` is only for event handlers.
- Use async APIs for I/O: `File.ReadAllTextAsync`, `HttpClient.GetStringAsync`, database drivers.
- For CPU-heavy work, `Task.Run` moves it to a background thread.

```quiz
? What does await do?
* Pauses the method until the task finishes, without blocking the thread
- Blocks the whole program
- Starts a new process

? How do you run three tasks at the same time and wait for all?
* Start them, then await Task.WhenAll
- await each one in turn
- Call .Result on each

? Which return type should an async method normally have?
* Task or Task<T>
- void
- object
```

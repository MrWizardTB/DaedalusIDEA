# Promises and async/await

JavaScript runs one piece of code at a time, but it can *wait* for slow things (network, files, timers) without blocking. A **Promise<T>** is a value that will be ready later: it eventually resolves with a `T` or rejects with an error.

```typescript run
function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function brew(drink: string): Promise<string> {
  await delay(20);
  return `${drink} is ready`;
}

async function main(): Promise<void> {
  console.log("ordering");
  const msg = await brew("tea");   // msg: string
  console.log(msg);
}

main();
console.log("main() returned; waiting…");
```

```output
ordering
main() returned; waiting…
tea is ready
```

![await pauses the async function, not the program](images/event-loop.svg)

An `async` function always returns a Promise. `await` pauses *that function* until the promise settles, while other code keeps running, which is why "main() returned" prints before "tea is ready".

## Errors

A rejected promise throws at the `await`, so ordinary `try`/`catch` works:

```typescript run
async function fetchUser(id: number): Promise<{ id: number; name: string }> {
  await new Promise((r) => setTimeout(r, 5));
  if (id !== 1) throw new Error(`user ${id} not found`);
  return { id, name: "Ada" };
}

async function main() {
  try {
    console.log((await fetchUser(1)).name);
    console.log((await fetchUser(2)).name);
  } catch (e) {
    console.log("error:", e instanceof Error ? e.message : e);
  }
}

main();
```

```output
Ada
error: user 2 not found
```

In a `catch`, the error has type `unknown` (with `strict`), because anything can be thrown. Check it with `instanceof Error` before using `.message`.

## Running in parallel

`await` one after another runs tasks in sequence. `Promise.all` starts them together and waits for all of them:

```typescript run
const wait = (ms: number, value: string) => new Promise<string>((r) => setTimeout(() => r(value), ms));

async function main() {
  const start = Date.now();
  const [a, b, c] = await Promise.all([wait(30, "a"), wait(30, "b"), wait(30, "c")]);
  const elapsed = Date.now() - start;
  console.log(a + b + c, elapsed < 90 ? "in parallel" : "in sequence");

  const results = await Promise.allSettled([wait(5, "ok"), Promise.reject(new Error("nope"))]);
  console.log(results.map((r) => r.status));

  const fastest = await Promise.race([wait(40, "slow"), wait(10, "fast")]);
  console.log(fastest);
}

main();
```

```output
abc in parallel
[ 'fulfilled', 'rejected' ]
fast
```

| Function | Resolves when |
|---|---|
| `Promise.all` | all succeed (rejects on the first failure) |
| `Promise.allSettled` | all finish, with each result's status |
| `Promise.race` | the first one settles |
| `Promise.any` | the first one succeeds |

## Typing fetch

`fetch` returns `Promise<Response>`, and `response.json()` returns `Promise<any>`. Give the result a type yourself, and validate it if it comes from outside:

```ts
interface Repo { name: string; stargazers_count: number }

async function stars(name: string): Promise<number> {
  const res = await fetch(`https://api.github.com/repos/${name}`);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const repo = (await res.json()) as Repo;
  return repo.stargazers_count;
}
```

```quiz
? What does an async function always return?
* A Promise
- The value directly
- undefined

? What does Promise.all do when one promise rejects?
- Ignores it
* Rejects with that error
- Waits forever

? What type does a caught error have under strict mode?
- Error
* unknown
- string
```

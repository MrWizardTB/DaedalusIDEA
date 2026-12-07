# Promises and async/await

JavaScript runs on a single thread, but it never waits idly: slow work such as timers, network requests and file reads happens in the background, and your code is called back when the result is ready.

## Callbacks and the event loop

```javascript run
console.log("1. start");
setTimeout(() => console.log("3. timer fired"), 0);
console.log("2. end of script");
```

```output
1. start
2. end of script
3. timer fired
```

Even with a delay of 0, the callback waits until the current code has finished.

## Promises

A **promise** stands for a value that will arrive later. It is *pending*, then either *fulfilled* with a value or *rejected* with an error:

```javascript run
function wait(ms, value) {
  return new Promise((resolve) => setTimeout(() => resolve(value), ms));
}

wait(50, "data")
  .then((value) => value.toUpperCase())
  .then((upper) => console.log("got", upper))
  .catch((err) => console.log("failed", err))
  .finally(() => console.log("done"));
```

```output
got DATA
done
```

## async and await

`await` pauses an `async` function until a promise settles, so asynchronous code reads like ordinary code. Errors are caught with plain `try`/`catch`:

```javascript run
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function fetchUser(id) {
  await wait(20);
  if (id < 0) throw new Error("no such user");
  return { id, name: `user${id}` };
}

async function main() {
  const user = await fetchUser(7);
  console.log(user.name);
  try {
    await fetchUser(-1);
  } catch (err) {
    console.log("error:", err.message);
  }
}

main();
```

```output
user7
error: no such user
```

## Running in parallel

Awaiting one by one runs tasks in sequence. `Promise.all` runs them at the same time and waits for all of them:

```javascript run
const wait = (ms, v) => new Promise((resolve) => setTimeout(() => resolve(v), ms));

async function main() {
  const start = Date.now();
  const results = await Promise.all([wait(100, "a"), wait(100, "b"), wait(100, "c")]);
  const took = Date.now() - start;
  console.log(results, took < 250 ? "in parallel" : "in sequence");

  const settled = await Promise.allSettled([wait(10, "ok"), Promise.reject(new Error("boom"))]);
  console.log(settled.map((r) => r.status));

  const first = await Promise.race([wait(50, "slow"), wait(10, "fast")]);
  console.log(first);
}

main();
```

```output
[ 'a', 'b', 'c' ] in parallel
[ 'fulfilled', 'rejected' ]
fast
```

| Function | Resolves when |
|---|---|
| `Promise.all` | All succeed (rejects as soon as one fails) |
| `Promise.allSettled` | All finish, successfully or not |
| `Promise.race` | The first one finishes |
| `Promise.any` | The first one succeeds |

## Fetching data

In browsers and in Node.js, `fetch` downloads data and returns a promise:

```javascript
async function loadTodo() {
  const response = await fetch("https://jsonplaceholder.typicode.com/todos/1");
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const todo = await response.json();
  console.log(todo.title);
}
```

Always check `response.ok`: `fetch` only rejects on network failures, not on errors like 404.

```quiz
? What does `setTimeout(fn, 0)` do?
* Runs fn after the current code has finished
- Runs fn immediately
- Never runs fn

? What can you use `await` inside?
* An async function (or the top level of a module)
- Any function
- Only loops

? Which function waits for several promises to run at the same time?
* Promise.all
- Promise.wait
- await all
```

# The DOM and Events

In a browser, the page is represented as the **DOM** (Document Object Model): a tree of objects, one per element. JavaScript reads and changes this tree, and the page updates at once. The examples in this chapter open in your browser.

## Finding elements

```html run
<h1 id="title">Hello</h1>
<p class="note">First note</p>
<p class="note">Second note</p>
<script>
  const title = document.getElementById("title");
  const firstNote = document.querySelector(".note");
  const allNotes = document.querySelectorAll(".note");

  title.textContent = "Hello, DOM!";
  firstNote.style.color = "crimson";
  allNotes.forEach((p, i) => (p.textContent += ` (#${i + 1})`));
</script>
```

`querySelector` takes any CSS selector and returns the first match; `querySelectorAll` returns them all.

## Creating and removing elements

```html run
<ul id="list"></ul>
<script>
  const list = document.getElementById("list");
  for (const fruit of ["apple", "pear", "plum"]) {
    const li = document.createElement("li");
    li.textContent = fruit;
    list.append(li);
  }
  list.lastElementChild.remove();
  list.firstElementChild.classList.add("favourite");
  list.insertAdjacentHTML("beforeend", "<li><em>added as HTML</em></li>");
</script>
<style>.favourite { font-weight: bold; }</style>
```

Use `textContent` for text from users. `innerHTML` interprets the string as HTML, which lets malicious input inject scripts.

## Events

`addEventListener` runs a function when something happens:

```html run
<button id="counter">Clicked 0 times</button>
<input id="name" placeholder="Type your name">
<p id="greeting"></p>
<script>
  let clicks = 0;
  document.getElementById("counter").addEventListener("click", (event) => {
    clicks++;
    event.target.textContent = `Clicked ${clicks} times`;
  });

  document.getElementById("name").addEventListener("input", (event) => {
    document.getElementById("greeting").textContent = `Hello, ${event.target.value || "stranger"}!`;
  });
</script>
```

| Event | Fires when |
|---|---|
| `click` | An element is clicked |
| `input` | A field's value changes |
| `submit` | A form is sent |
| `keydown` | A key is pressed |
| `mouseover` | The pointer enters an element |
| `DOMContentLoaded` | The HTML has been read |

## Forms

`event.preventDefault()` stops the browser's default action, such as reloading the page when a form is sent:

```html run
<form id="todo-form">
  <input name="task" required placeholder="New task">
  <button>Add</button>
</form>
<ul id="todos"></ul>
<script>
  document.getElementById("todo-form").addEventListener("submit", (event) => {
    event.preventDefault();
    const form = event.target;
    const li = document.createElement("li");
    li.textContent = form.task.value;
    li.addEventListener("click", () => li.classList.toggle("done"));
    document.getElementById("todos").append(li);
    form.reset();
  });
</script>
<style>.done { text-decoration: line-through; color: gray; } li { cursor: pointer; }</style>
```

## Event delegation

Instead of one listener per item, put one on the parent and check `event.target`. It also works for items added later:

```html run
<div id="palette">
  <button data-color="tomato">Tomato</button>
  <button data-color="seagreen">Sea green</button>
  <button data-color="steelblue">Steel blue</button>
</div>
<p id="sample" style="padding: 1rem; color: white; background: gray;">Pick a colour</p>
<script>
  document.getElementById("palette").addEventListener("click", (event) => {
    const button = event.target.closest("button");
    if (!button) return;
    const sample = document.getElementById("sample");
    sample.style.background = button.dataset.color;
    sample.textContent = button.dataset.color;
  });
</script>
```

`data-*` attributes store custom values in HTML; `element.dataset` reads them.

## Storing data in the browser

```html run
<p>You have visited this page <strong id="visits"></strong> times.</p>
<script>
  const visits = Number(localStorage.getItem("visits") ?? 0) + 1;
  localStorage.setItem("visits", visits);
  document.getElementById("visits").textContent = visits;
</script>
```

Reload the page to see the counter grow. `localStorage` keeps strings for this site even after the browser is closed.

```quiz
? Which method finds the first element matching a CSS selector?
* document.querySelector
- document.getElementsByCss
- document.find

? Why prefer `textContent` over `innerHTML` for user input?
* innerHTML interprets the text as HTML, which can run injected code
- textContent is the only one that works
- innerHTML is slower to type

? What does `event.preventDefault()` do in a submit handler?
* Stops the browser from sending the form and reloading the page
- Deletes the form
- Stops other listeners from running
```

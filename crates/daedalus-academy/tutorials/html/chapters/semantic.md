# Semantic Layout

*Semantic* elements say what a part of the page **is**, not how it looks. They help screen readers, search engines and other developers understand the page, and they give CSS meaningful hooks.

```html run
<header>
  <h1>The Daily Byte</h1>
  <nav>
    <a href="#news">News</a> · <a href="#tech">Tech</a> · <a href="#about">About</a>
  </nav>
</header>

<main>
  <article>
    <h2>Rust 2.0 Announced</h2>
    <p><time datetime="2026-12-07">7 December 2026</time></p>
    <p>An imaginary article about a new release...</p>
    <section>
      <h3>What's new</h3>
      <p>Faster builds and friendlier errors.</p>
    </section>
  </article>

  <aside>
    <h3>Related</h3>
    <ul><li><a href="#">Rust 1.0, ten years on</a></li></ul>
  </aside>
</main>

<footer>
  <p>&copy; 2026 The Daily Byte</p>
</footer>
```

## The landmark elements

| Element | Contains |
|---|---|
| `<header>` | Introductory content: logo, title, navigation |
| `<nav>` | Main navigation links |
| `<main>` | The page's main content; only one per page |
| `<article>` | A self-contained piece: a post, a news story, a comment |
| `<section>` | A thematic group of content, usually with a heading |
| `<aside>` | Content beside the main content: related links, notes |
| `<footer>` | Closing content: copyright, contact links |

## div and span

`<div>` and `<span>` have no meaning at all. Use them only for styling hooks when no semantic element fits:

```html run
<p>Status: <span class="badge" style="background: #cfc; padding: 2px 6px;">online</span></p>
<div class="card" style="border: 1px solid #ccc; padding: 1em;">A card layout box.</div>
```

## Other meaningful elements

```html run
<p>The meeting is on <time datetime="2027-01-15T10:00">15 January at 10:00</time>.</p>
<address>
  Contact: <a href="mailto:editor@example.com">editor@example.com</a>
</address>
<details>
  <summary>Show the answer</summary>
  <p>The answer is 42.</p>
</details>
```

`<details>` and `<summary>` make a box that opens and closes without any JavaScript.

## Why it matters

- Screen-reader users jump between landmarks such as *main* and *navigation*.
- Search engines weigh content in `<main>` and `<article>` more than in footers.
- The code explains itself: `<nav>` says more than `<div class="nav">`.

```quiz
? How many `<main>` elements should a page have?
* One
- One per section
- As many as needed

? Which element suits a self-contained blog post?
- <section>
* <article>
- <div>

? What do `<details>` and `<summary>` create?
* A box that the user can open and close
- A summary of the whole page
- A tooltip
```

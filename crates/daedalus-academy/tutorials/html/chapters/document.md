# Page Structure

A complete HTML document has the same skeleton every time:

```html run
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>My Page</title>
  </head>
  <body>
    <h1>Welcome</h1>
    <p>The visible content goes in the body.</p>
  </body>
</html>
```

| Part | Purpose |
|---|---|
| `<!DOCTYPE html>` | Tells the browser this is a modern HTML document |
| `<html lang="en">` | The root element; `lang` gives the page's language |
| `<head>` | Information **about** the page: title, character set, styles |
| `<meta charset="utf-8">` | The text encoding; always use UTF-8 |
| `<title>` | The text in the browser tab and in bookmarks |
| `<body>` | Everything that appears on the page |

## The document tree

Nested elements form a tree. The browser builds this tree, called the **DOM** (Document Object Model), and JavaScript can read and change it.

```text
html
├── head
│   ├── meta
│   └── title
└── body
    ├── h1
    └── p
```

## Whitespace

Browsers collapse runs of spaces and new lines into a single space. Line breaks in your source do not create line breaks on the page:

```html run
<p>These words
     are spread    over
  several lines, but show on one.</p>
<p>Use a new paragraph<br>or a line break element to break a line.</p>
```

## Comments

Comments are notes for people reading the source; the browser does not show them:

```html run
<!-- This is a comment. -->
<p>Only this paragraph is visible.</p>
```

## Saving and opening files

Save a page with the `.html` extension and open it with a browser (double-click it, or drag it into a browser window). The main page of a website is usually called `index.html`.

```quiz
? Where does the page's visible content go?
- <head>
* <body>
- <title>

? What does `<title>` control?
* The text in the browser tab
- The biggest heading on the page
- The file name

? How does the browser show three spaces in a row in normal text?
- As three spaces
* As one space
- As a line break
```

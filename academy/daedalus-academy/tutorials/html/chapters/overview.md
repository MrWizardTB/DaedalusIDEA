# HTML Overview

**HTML** (HyperText Markup Language) describes the structure and content of web pages. Every page you visit is an HTML document that the browser reads and turns into what you see. HTML is not a programming language: it has no loops or variables. It *marks up* content, saying "this is a heading", "this is a link", "this is a list".

Three languages work together on the web:

| Language | Role |
|---|---|
| **HTML** | Structure and content |
| **CSS** | Presentation: colours, fonts, layout |
| **JavaScript** | Behaviour: reacting to clicks, changing the page |

## Your first page

Press **Try it**: the example is saved as `index.html` and opens in your web browser.

```html run
<h1>Hello, HTML!</h1>
<p>This is my first web page.</p>
```

`<h1>` marks a top-level heading and `<p>` a paragraph. These markers are called **tags**.

## How tags work

Most elements have an opening tag, content, and a closing tag with a slash:

```html
<p>Some text</p>
```

Elements can be nested inside each other:

```html run
<p>This paragraph has <strong>important</strong> and <em>emphasised</em> words.</p>
```

## A short history

- 1991: Tim Berners-Lee publishes the first description of HTML at CERN.
- 1999: HTML 4.01 becomes the standard for a decade.
- 2014: HTML5 adds semantic elements, video, audio and much more.
- Today: HTML is a *living standard*, updated continuously.

> You only need a text editor and a browser to write HTML. In Daedalus Academy, edit any example after **Try it** opens it, save, and reload the browser to see your change.

```quiz
? What does HTML describe?
* The structure and content of a page
- The colours and fonts of a page
- How a page reacts to clicks

? Which language is responsible for presentation (colours, layout)?
- HTML
* CSS
- JavaScript

? How is a closing tag written?
- <p/>
* </p>
- <end p>
```

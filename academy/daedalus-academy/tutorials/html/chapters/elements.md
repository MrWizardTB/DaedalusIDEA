# Elements and Attributes

An **element** is everything from an opening tag to its closing tag. **Attributes** add extra information to an element and are written inside the opening tag as `name="value"`.

```html run
<a href="https://www.w3.org/" title="The World Wide Web Consortium">A link with two attributes</a>
```

Here `href` says where the link goes and `title` shows a tooltip when you hover.

## Empty elements

Some elements have no content and no closing tag:

```html run
<p>First line<br>Second line</p>
<hr>
<img src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='120' height='40'%3E%3Crect width='120' height='40' rx='6' fill='%23d9a441'/%3E%3C/svg%3E" alt="A gold rectangle">
```

| Element | Meaning |
|---|---|
| `<br>` | Line break |
| `<hr>` | Thematic break (a horizontal line) |
| `<img>` | Image |
| `<input>` | Form field |
| `<meta>` | Information in the head |

## Global attributes

Any element can have these:

| Attribute | Purpose |
|---|---|
| `id` | A unique name for the element, used by links, CSS and JavaScript |
| `class` | One or more group names, mainly for CSS |
| `style` | CSS rules for this element only |
| `title` | Extra information shown as a tooltip |
| `lang` | The language of the content |
| `hidden` | Hides the element |

```html run
<p id="intro" class="note big" title="Hover text">Hover over this paragraph.</p>
<p style="color: crimson;">This paragraph is styled inline.</p>
<p hidden>You cannot see this one.</p>
```

## Block and inline elements

**Block** elements, such as `<p>`, `<h1>`, `<div>` and `<ul>`, start on a new line and take the full width. **Inline** elements, such as `<a>`, `<strong>`, `<em>` and `<span>`, sit inside a line of text.

```html run
<div style="background: #eef;">A div is a generic block container.</div>
<p>A <span style="background: #ffd;">span</span> is a generic inline container.</p>
```

## Rules of thumb

- Write tag and attribute names in lowercase.
- Always quote attribute values.
- Close every element that has a closing tag, and nest correctly: `<p><em>yes</em></p>`, not `<p><em>no</p></em>`.

```quiz
? In `<img src="cat.jpg" alt="A cat">`, what is `alt`?
- An element
* An attribute
- A tag

? Which element has no closing tag?
- <p>
* <br>
- <div>

? Which attribute must be unique on the page?
* id
- class
- style
```

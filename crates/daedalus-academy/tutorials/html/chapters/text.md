# Headings, Paragraphs and Text

## Headings

HTML has six levels of headings, `<h1>` (most important) to `<h6>`. Use them to outline the page, like the chapters and sections of a book, not to make text big. Use one `<h1>` per page.

```html run
<h1>Cooking Basics</h1>
<h2>Knife Skills</h2>
<h3>Holding the Knife</h3>
<h3>Chopping an Onion</h3>
<h2>Heat</h2>
<h4>Level 4</h4>
<h5>Level 5</h5>
<h6>Level 6</h6>
```

Screen readers and search engines use headings to understand and navigate the page.

## Paragraphs and line breaks

```html run
<p>A paragraph is a block of text. The browser adds space before and after it.</p>
<p>Inside a paragraph, a line break<br>starts a new line without a new paragraph.</p>
<p>For a poem or an address, line breaks are the right tool:<br>
   221B Baker Street<br>
   London</p>
```

## Text-level elements

| Element | Meaning | Default look |
|---|---|---|
| `<strong>` | Strong importance | **bold** |
| `<em>` | Stress emphasis | *italic* |
| `<mark>` | Highlighted, relevant text | yellow background |
| `<small>` | Side comments, fine print | smaller |
| `<del>`, `<ins>` | Removed and inserted text | struck through, underlined |
| `<sub>`, `<sup>` | Subscript, superscript | lowered, raised |
| `<code>` | A piece of code | monospace |
| `<kbd>` | Keyboard input | monospace |
| `<abbr>` | An abbreviation | dotted underline with `title` |

```html run
<p>This is <strong>very important</strong> and this is <em>stressed</em>.</p>
<p>Search results for <mark>orbit</mark>: low orbit, high orbit.</p>
<p>Water is H<sub>2</sub>O and E = mc<sup>2</sup>.</p>
<p>Price: <del>$30</del> <ins>$20</ins> <small>(offer ends Sunday)</small></p>
<p>Press <kbd>Ctrl</kbd> + <kbd>S</kbd> to run <code>save()</code>.</p>
<p><abbr title="HyperText Markup Language">HTML</abbr> is fun.</p>
```

Use `<strong>` and `<em>` for meaning. If you only want a visual style, use CSS.

## Quotations and preformatted text

```html run
<blockquote cite="https://example.com/speech">
  <p>The best way to predict the future is to invent it.</p>
</blockquote>
<p>As the saying goes, <q>practice makes perfect</q>.</p>
<pre>
Preformatted text   keeps
    its spaces and
line breaks.
</pre>
```

## Special characters

Some characters have meaning in HTML and must be written as *entities*:

| Write | To show |
|---|---|
| `&lt;` | < |
| `&gt;` | > |
| `&amp;` | & |
| `&quot;` | " |
| `&nbsp;` | a non-breaking space |
| `&copy;` | © |

```html run
<p>In HTML, a paragraph starts with &lt;p&gt; &amp; ends with &lt;/p&gt;.</p>
<p>&copy; 2026 Daedalus Academy</p>
```

```quiz
? How many `<h1>` elements should a page normally have?
* One
- Six
- As many as you like

? Which element marks text of strong importance?
- <b>
* <strong>
- <big>

? How do you show a literal `<` on the page?
- \<
* &lt;
- <<
```

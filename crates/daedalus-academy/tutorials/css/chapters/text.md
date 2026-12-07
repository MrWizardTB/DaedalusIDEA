# Text and Fonts

## Font properties

```html run
<style>
  .demo {
    font-family: "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    font-size: 1.25rem;
    font-weight: 600;
    font-style: italic;
    line-height: 1.6;
    letter-spacing: 0.02em;
  }
  .mono { font-family: ui-monospace, Consolas, monospace; }
  .serif { font-family: Georgia, "Times New Roman", serif; }
</style>
<p class="demo">A paragraph with several font properties.</p>
<p class="mono">A monospace paragraph, like code.</p>
<p class="serif">A serif paragraph, like a book.</p>
```

`font-family` is a list of fallbacks: the browser uses the first one installed. Always end with a generic family: `serif`, `sans-serif`, `monospace`, `cursive` or `system-ui`.

## The font shorthand

```css
/* style weight size/line-height family */
font: italic 600 1.25rem/1.6 Georgia, serif;
```

## Text properties

| Property | Example values |
|---|---|
| `color` | `#333` |
| `text-align` | `left`, `center`, `right`, `justify` |
| `text-decoration` | `underline`, `line-through`, `none` |
| `text-transform` | `uppercase`, `lowercase`, `capitalize` |
| `text-indent` | `2em` |
| `white-space` | `nowrap`, `pre` |
| `text-overflow` | `ellipsis` (with `overflow: hidden` and `white-space: nowrap`) |

```html run
<style>
  .c { text-align: center; }
  .u { text-transform: uppercase; letter-spacing: 0.1em; }
  .strike { text-decoration: line-through; color: gray; }
  .wavy { text-decoration: underline wavy red; }
  .clip { width: 220px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; border: 1px solid #ccc; }
</style>
<p class="c">Centred text</p>
<p class="u">Small caps feel</p>
<p class="strike">Finished task</p>
<p class="wavy">Spellling mistake</p>
<p class="clip">This sentence is far too long to fit in the box, so it ends with an ellipsis.</p>
```

## Web fonts

`@font-face` loads a font file that ships with your site:

```css
@font-face {
  font-family: "Inter";
  src: url("fonts/inter.woff2") format("woff2");
  font-weight: 100 900;
  font-display: swap;
}
body { font-family: "Inter", system-ui, sans-serif; }
```

`font-display: swap` shows text in a fallback font immediately and swaps when the web font arrives.

## Readable text

- Body text of at least 16px (`1rem`).
- A `line-height` around 1.5.
- Lines of roughly 45 to 75 characters: `max-width: 65ch`.
- Enough contrast between text and background.

```html run
<style>
  article { max-width: 65ch; margin: 0 auto; font: 1.0625rem/1.6 Georgia, serif; color: #222; }
</style>
<article>
  <h2>Readable by design</h2>
  <p>Long lines are tiring to read, because the eye struggles to find the start of the next line. Limiting the measure to about 65 characters and giving lines room to breathe makes long text comfortable, on any screen.</p>
</article>
```

```quiz
? Why end `font-family` with a generic name like `sans-serif`?
* So there is always a fallback if the named fonts are missing
- It makes the text bold
- Browsers require exactly one generic font

? Which property makes text uppercase without changing the HTML?
- font-variant
* text-transform
- text-case

? About how many characters per line are comfortable to read?
- 20–30
* 45–75
- 120–150
```

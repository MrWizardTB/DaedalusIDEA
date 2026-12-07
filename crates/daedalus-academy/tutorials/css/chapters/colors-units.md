# Colours and Units

## Colours

CSS accepts colours in several notations:

| Notation | Example |
|---|---|
| Name | `tomato`, `steelblue`, `white` |
| Hex | `#ff6347`, short form `#f63` |
| Hex with alpha | `#ff634780` (50% transparent) |
| `rgb()` | `rgb(255 99 71)`, `rgb(255 99 71 / 0.5)` |
| `hsl()` | `hsl(9 100% 64%)`: hue, saturation, lightness |
| `transparent`, `currentColor` | Fully transparent; the element's text colour |

```html run
<style>
  .swatch { display: inline-block; width: 90px; height: 60px; margin: 4px;
            color: white; font: 12px sans-serif; padding: 4px; border-radius: 6px; }
</style>
<div class="swatch" style="background: tomato;">tomato</div>
<div class="swatch" style="background: #2e8b57;">#2e8b57</div>
<div class="swatch" style="background: rgb(70 130 180);">rgb()</div>
<div class="swatch" style="background: hsl(280 60% 50%);">hsl()</div>
<div class="swatch" style="background: rgb(0 0 0 / 0.4);">40% black</div>
```

`hsl()` is easy to adjust by hand: keep the hue and change the lightness to get lighter and darker shades of one colour.

```html run
<style>
  .shade { display: inline-block; width: 60px; height: 40px; }
</style>
<div class="shade" style="background: hsl(200 70% 20%);"></div>
<div class="shade" style="background: hsl(200 70% 35%);"></div>
<div class="shade" style="background: hsl(200 70% 50%);"></div>
<div class="shade" style="background: hsl(200 70% 65%);"></div>
<div class="shade" style="background: hsl(200 70% 80%);"></div>
```

## Units

| Unit | Relative to |
|---|---|
| `px` | A CSS pixel |
| `%` | The parent's size (for widths), or the font size (for `line-height`) |
| `em` | The element's own font size |
| `rem` | The root (`<html>`) font size, normally 16px |
| `vw`, `vh` | 1% of the viewport width or height |
| `ch` | The width of the "0" character |

```html run
<style>
  html { font-size: 16px; }
  .rem { font-size: 1.5rem; }        /* 24px */
  .parent { font-size: 20px; }
  .em { font-size: 1.5em; }          /* 1.5 × 20px = 30px */
  .half { width: 50%; background: #def; }
  .measure { max-width: 30ch; background: #ffe; }
</style>
<p class="rem">1.5rem text</p>
<div class="parent"><p class="em">1.5em inside a 20px parent</p></div>
<div class="half">50% of the parent's width</div>
<p class="measure">This paragraph is at most thirty characters wide, so its lines stay readable.</p>
```

Use `rem` for font sizes and spacing so pages respect the user's preferred text size; use `%`, `vw` and `fr` (in Grid) for flexible layouts.

## calc(), min(), max(), clamp()

```html run
<style>
  .sidebar-layout { width: calc(100% - 200px); background: #efe; }
  .fluid { font-size: clamp(1rem, 4vw, 2.5rem); }
</style>
<div class="sidebar-layout">100% minus 200px</div>
<p class="fluid">Resize the window: this text grows and shrinks between two limits.</p>
```

```quiz
? What is `2rem` when the root font size is 16px?
* 32px
- 2px
- It depends on the parent

? Which notation adds transparency?
- #ff0000
* rgb(255 0 0 / 0.5)
- red

? What does `clamp(1rem, 4vw, 2rem)` do?
* Uses 4vw, but never less than 1rem or more than 2rem
- Picks a random value between the limits
- Always uses 2rem
```

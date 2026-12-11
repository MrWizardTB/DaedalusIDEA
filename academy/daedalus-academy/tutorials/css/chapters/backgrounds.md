# Backgrounds, Borders and Shadows

## Backgrounds

```html run
<style>
  .solid { background-color: #fde68a; }
  .gradient { background: linear-gradient(135deg, #f97316, #db2777); color: white; }
  .radial { background: radial-gradient(circle at 30% 30%, #fff, #60a5fa); }
  .stripes { background: repeating-linear-gradient(45deg, #eee 0 10px, #ddd 10px 20px); }
  div { padding: 1.5rem; margin-bottom: 8px; border-radius: 8px; }
</style>
<div class="solid">background-color</div>
<div class="gradient">linear-gradient</div>
<div class="radial">radial-gradient</div>
<div class="stripes">repeating-linear-gradient</div>
```

Images are set with `background-image: url("photo.jpg")`, and these properties control them:

| Property | Common values |
|---|---|
| `background-size` | `cover` (fill the box), `contain` (fit inside), `100px auto` |
| `background-position` | `center`, `top right`, `50% 20%` |
| `background-repeat` | `no-repeat`, `repeat-x` |
| `background-attachment` | `fixed` (stays still while scrolling) |

## Borders

```html run
<style>
  .b { padding: 10px; margin: 8px 0; }
  .b1 { border: 2px solid #333; }
  .b2 { border: 3px dashed teal; }
  .b3 { border: 4px double crimson; }
  .b4 { border-bottom: 3px solid orange; }
  .round { border: 2px solid #6366f1; border-radius: 12px; }
  .pill { border: 2px solid #10b981; border-radius: 999px; display: inline-block; padding: 4px 14px; }
  .circle { width: 70px; height: 70px; border-radius: 50%; background: #f59e0b; }
</style>
<div class="b b1">solid</div>
<div class="b b2">dashed</div>
<div class="b b3">double</div>
<div class="b b4">bottom only</div>
<div class="b round">rounded corners</div>
<span class="pill">pill</span>
<div class="circle"></div>
```

## Shadows

`box-shadow` takes an x offset, a y offset, a blur, an optional spread and a colour. `text-shadow` is the same for text:

```html run
<style>
  .card { width: 240px; padding: 1rem; margin: 20px; border-radius: 10px; background: white;
          box-shadow: 0 4px 12px rgb(0 0 0 / 0.15); }
  .lifted { box-shadow: 0 1px 2px rgb(0 0 0 / 0.1), 0 12px 32px rgb(0 0 0 / 0.2); }
  .inset { box-shadow: inset 0 2px 6px rgb(0 0 0 / 0.25); }
  h2 { text-shadow: 2px 2px 0 #fcd34d; }
</style>
<h2>Text with a shadow</h2>
<div class="card">A soft card shadow</div>
<div class="card lifted">Two layered shadows</div>
<div class="card inset">An inset shadow</div>
```

## Opacity and outline

```html run
<style>
  .faded { opacity: 0.4; }
  button { padding: 8px 16px; }
  button:focus-visible { outline: 3px solid #2563eb; outline-offset: 3px; }
</style>
<p class="faded">40% opacity: the whole element, children included.</p>
<button>Tab to me</button>
```

An `outline` is drawn outside the border and takes no space, which makes it ideal for focus rings.

```quiz
? Which value makes a background image fill the whole box, cropping if needed?
* cover
- contain
- fill

? How do you make a square element into a circle?
- border-style: circle
* border-radius: 50%
- shape: circle

? What does `box-shadow: inset ...` do?
* Draws the shadow inside the box
- Removes the shadow
- Draws the shadow behind the text
```

# The Cascade and Specificity

Several rules often set the same property on the same element. The **cascade** decides which one wins.

## 1. Specificity

A more specific selector beats a less specific one, whatever their order:

| Selector type | Weight |
|---|---|
| Inline `style` attribute | Beats all selectors |
| ID (`#main`) | 1-0-0 |
| Class, attribute, pseudo-class (`.btn`, `[type]`, `:hover`) | 0-1-0 |
| Element, pseudo-element (`p`, `::before`) | 0-0-1 |

Compare the counts from left to right: `#nav a` (1-0-1) beats `.menu a.link` (0-2-1).

```html run
<style>
  #special { color: green; }   /* 1-0-0 */
  .text { color: blue; }       /* 0-1-0 */
  p { color: red; }            /* 0-0-1 */
</style>
<p class="text" id="special">Which colour am I? (green: the ID wins)</p>
<p class="text">And me? (blue: the class beats the element)</p>
```

## 2. Order

When specificity is equal, the rule that comes **last** wins:

```html run
<style>
  .box { background: lightblue; }
  .box { background: lightgreen; }
</style>
<p class="box">Light green: the later rule wins.</p>
```

## 3. Importance

`!important` beats normal declarations. It makes styles hard to override, so treat it as a last resort.

```html run
<style>
  p { color: purple !important; }
</style>
<p style="color: orange;">Purple, even over the inline style.</p>
```

## Inheritance

Some properties, mostly text-related ones like `color`, `font-family` and `line-height`, are **inherited** by children. Others, like `border`, `margin` and `background`, are not.

```html run
<style>
  article { color: #345; font-family: Georgia, serif; border: 2px solid #ccc; padding: 8px; }
  .loud { color: inherit; border: inherit; }
</style>
<article>
  <p>This paragraph inherits the colour and font, but not the border.</p>
  <p class="loud">This one is forced to inherit the border too.</p>
</article>
```

The keywords `inherit`, `initial` and `unset` control inheritance explicitly.

## Keeping specificity low

- Style mostly with classes; avoid IDs in CSS.
- Avoid long selector chains like `body div.main ul li a`.
- Then a new rule written later can override an old one without a fight.

```quiz
? Which wins: `.btn { color: blue }` or `button { color: red }` on `<button class="btn">`?
* blue: a class is more specific than an element
- red: element selectors win
- whichever comes last

? Two rules have the same specificity. Which applies?
- The first one
* The last one

? Which of these properties is inherited by default?
* color
- border
- margin
```

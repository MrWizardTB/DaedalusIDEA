# Accessibility Basics

An *accessible* page works for everyone: people using screen readers, keyboards, voice control, magnifiers, or a phone in bright sunlight. Most of it comes from writing ordinary HTML well.

## The essentials

1. **Use the right element.** A `<button>` is focusable, works with Enter and Space, and is announced as a button. A `<div>` with a click handler is none of these.
2. **Label every form field** with a `<label>`.
3. **Give images alt text**, or `alt=""` when decorative.
4. **Use headings in order** to outline the page.
5. **Make link text meaningful**: "Download the report", not "click here".
6. **Set the page language**: `<html lang="en">`.

```html run
<!-- Good: a real button, reachable with Tab and usable with Enter -->
<button type="button" onclick="this.textContent = 'Thanks!'">Like</button>

<!-- Bad: looks clickable, but keyboard users cannot reach it -->
<div onclick="this.textContent = 'Thanks!'" style="display:inline-block; padding:4px 8px; border:1px solid #999;">Like</div>
```

Press **Tab** in the browser after **Try it**: focus lands on the button but skips the div.

## Keyboard focus

Everything that works with a mouse must work with the keyboard. Never remove the focus outline without providing another visible one.

## ARIA, sparingly

ARIA attributes add information that HTML cannot express. The first rule of ARIA: **if an HTML element does the job, use it instead**.

```html run
<button type="button" aria-expanded="false" aria-controls="menu"
        onclick="const open = this.getAttribute('aria-expanded') === 'true';
                 this.setAttribute('aria-expanded', String(!open));
                 document.getElementById('menu').hidden = open;">
  Menu
</button>
<ul id="menu" hidden>
  <li><a href="#">Profile</a></li>
  <li><a href="#">Settings</a></li>
</ul>
<p aria-live="polite" id="status"></p>
```

| Attribute | Means |
|---|---|
| `aria-label` | A name for an element with no visible text, such as an icon button |
| `aria-expanded` | Whether a toggle's content is open |
| `aria-live="polite"` | Announce changes to this region |
| `aria-hidden="true"` | Hide decorative content from screen readers |

## Colour and contrast

Text needs enough contrast with its background (at least 4.5 : 1 for normal text), and colour must never be the only signal: add text or an icon to red error fields.

```quiz
? What is the first rule of ARIA?
* If a native HTML element does the job, use it instead
- Add aria-label to every element
- ARIA replaces HTML

? Why is a `<div onclick>` worse than a `<button>`?
* Keyboard and screen-reader users cannot use it properly
- It is slower
- It cannot be styled

? Is colour alone enough to show that a field has an error?
- Yes
* No, add text or an icon too
```

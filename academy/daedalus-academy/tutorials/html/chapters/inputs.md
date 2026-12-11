# Input Types

The `type` attribute of `<input>` changes what kind of value it accepts, how it looks, and which keyboard phones show.

```html run
<form>
  <p><label>Text <input type="text"></label></p>
  <p><label>Password <input type="password"></label></p>
  <p><label>Email <input type="email"></label></p>
  <p><label>Website <input type="url"></label></p>
  <p><label>Phone <input type="tel"></label></p>
  <p><label>Search <input type="search"></label></p>
  <p><label>Number <input type="number" min="0" max="10" step="1"></label></p>
  <p><label>Range <input type="range" min="0" max="100"></label></p>
</form>
```

## Dates, colours and files

```html run
<form>
  <p><label>Date <input type="date"></label></p>
  <p><label>Time <input type="time"></label></p>
  <p><label>Date and time <input type="datetime-local"></label></p>
  <p><label>Month <input type="month"></label></p>
  <p><label>Colour <input type="color" value="#d9a441"></label></p>
  <p><label>File <input type="file" accept="image/*" multiple></label></p>
</form>
```

## Choices

| Type | Use |
|---|---|
| `checkbox` | Yes/no, or several choices |
| `radio` | One choice from a group |
| `hidden` | A value the user does not see |
| `submit`, `reset`, `button` | Buttons (prefer the `<button>` element) |

## Useful attributes

| Attribute | Effect |
|---|---|
| `value` | The initial value |
| `placeholder` | A hint shown while the field is empty |
| `required` | The field must be filled in |
| `disabled` | Not editable and not submitted |
| `readonly` | Not editable, but submitted |
| `autofocus` | Focused when the page opens |
| `autocomplete` | Hints for the browser's autofill, like `email` or `new-password` |
| `list` | Suggestions from a `<datalist>` |

```html run
<label>Favourite language
  <input list="langs" name="lang" placeholder="Start typing...">
</label>
<datalist id="langs">
  <option value="Python">
  <option value="Rust">
  <option value="JavaScript">
  <option value="Go">
</datalist>
```

## Output and progress

```html run
<form oninput="sum.value = Number(a.value) + Number(b.value)">
  <input id="a" type="number" value="2"> +
  <input id="b" type="number" value="3"> =
  <output name="sum" for="a b">5</output>
</form>
<p><label>Upload: <progress value="70" max="100">70%</progress></label></p>
<p><label>Disk: <meter value="0.8" low="0.3" high="0.7">80%</meter></label></p>
```

```quiz
? Which input type shows a slider?
- slider
* range
- number

? What is the difference between `disabled` and `readonly`?
* A readonly field is still submitted; a disabled one is not
- There is no difference
- A disabled field can still be edited

? Which element provides suggestions for an input with `list`?
- <select>
* <datalist>
- <options>
```

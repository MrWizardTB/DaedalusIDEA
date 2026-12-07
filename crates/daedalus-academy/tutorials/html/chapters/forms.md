# Forms

Forms collect input from users: search boxes, sign-up pages, settings. A `<form>` groups the fields, and its `action` says where to send them.

```html run
<form action="" method="get">
  <label for="name">Your name</label>
  <input id="name" name="name" type="text" placeholder="Ada Lovelace">

  <label for="email">Email</label>
  <input id="email" name="email" type="email">

  <button type="submit">Send</button>
</form>
```

| Part | Purpose |
|---|---|
| `action` | The URL that receives the data (empty: this same page, so after **Send** the data shows in the address bar, like `?name=Ada&email=...`) |
| `method` | `get` (data in the URL, for searches) or `post` (data in the request body, for changes) |
| `name` | The field's name in the submitted data |
| `<label>` | The visible name of a field |
| `<button type="submit">` | Sends the form |

## Labels

Always label fields. `for` must match the field's `id`. Clicking the label then focuses the field, and screen readers announce the label:

```html run
<p>
  <label for="city">City</label><br>
  <input id="city" name="city">
</p>
<p>
  <label><input type="checkbox" name="news"> Send me the newsletter</label>
</p>
```

Wrapping the field in the `<label>` works too, without `for` and `id`.

## Text areas and selects

```html run
<form>
  <p>
    <label for="msg">Message</label><br>
    <textarea id="msg" name="message" rows="4" cols="40">Write here...</textarea>
  </p>
  <p>
    <label for="size">Size</label>
    <select id="size" name="size">
      <option value="s">Small</option>
      <option value="m" selected>Medium</option>
      <option value="l">Large</option>
    </select>
  </p>
</form>
```

## Radio buttons and checkboxes

Radio buttons with the same `name` form a group where only one can be chosen. `<fieldset>` and `<legend>` group and title related fields:

```html run
<form>
  <fieldset>
    <legend>Delivery</legend>
    <label><input type="radio" name="delivery" value="standard" checked> Standard</label>
    <label><input type="radio" name="delivery" value="express"> Express</label>
  </fieldset>
  <fieldset>
    <legend>Extras</legend>
    <label><input type="checkbox" name="gift"> Gift wrap</label>
    <label><input type="checkbox" name="card"> Greeting card</label>
  </fieldset>
</form>
```

## Built-in validation

The browser can check fields before the form is sent:

```html run
<form>
  <p><label>Username <input name="user" required minlength="3" maxlength="16"></label></p>
  <p><label>Age <input name="age" type="number" min="13" max="120"></label></p>
  <p><label>Code <input name="code" pattern="[A-Z]{3}-[0-9]{3}" title="Like ABC-123"></label></p>
  <button>Check</button>
</form>
```

Try sending it empty or with wrong values. Always validate on the server too: browser checks are a convenience, not security.

```quiz
? Which attribute links a `<label>` to its field?
- name
* for (matching the field's id)
- link

? Radio buttons form one group when they share the same...
* name
- id
- value

? Which method should a search form use?
* get
- post
```

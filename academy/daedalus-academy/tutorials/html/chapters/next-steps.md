# Where to Go Next

You can now structure a complete web page: text, links, images, lists, tables, forms, media and semantic landmarks. Here is a small page that combines them:

```html run
<header>
  <h1>Ada's Bakery</h1>
  <nav><a href="#menu">Menu</a> · <a href="#order">Order</a></nav>
</header>
<main>
  <section id="menu">
    <h2>Today's menu</h2>
    <table border="1">
      <caption>Prices include tax</caption>
      <tr><th scope="col">Item</th><th scope="col">Price</th></tr>
      <tr><td>Sourdough loaf</td><td>$6</td></tr>
      <tr><td>Croissant</td><td>$3</td></tr>
    </table>
  </section>
  <section id="order">
    <h2>Order ahead</h2>
    <form>
      <p><label>Name <input name="name" required autocomplete="name"></label></p>
      <p><label>Item
        <select name="item"><option>Sourdough loaf</option><option>Croissant</option></select>
      </label></p>
      <p><label>Pick-up time <input type="time" name="time" min="07:00" max="18:00"></label></p>
      <button>Place order</button>
    </form>
  </section>
</main>
<footer><p>&copy; 2026 Ada's Bakery</p></footer>
```

## Practice ideas

- A personal home page with an "about me" section, a list of hobbies and a photo.
- A recipe page with ingredients (a list) and steps (an ordered list).
- A survey form that uses every input type from this tutorial.

## Next tutorials

- **CSS** turns this structure into a design: colours, fonts and layout.
- **JavaScript** makes the page interactive.

## Checking your HTML

- Your browser's **developer tools** (F12) show the DOM tree and any errors.
- The W3C validator (validator.w3.org) reports invalid markup.
- Lighthouse, built into Chromium browsers, checks accessibility.

```quiz
? Which tool shows the DOM tree of the page you are viewing?
* The browser's developer tools (F12)
- The address bar
- The page source only

? After HTML, which language should you learn to style pages?
- JavaScript
* CSS
- SQL
```

# Lists

HTML has three kinds of list.

## Unordered lists

`<ul>` is for items whose order does not matter. Each item is an `<li>`:

```html run
<h3>Shopping list</h3>
<ul>
  <li>Bread</li>
  <li>Cheese</li>
  <li>Tomatoes</li>
</ul>
```

## Ordered lists

`<ol>` numbers its items, for steps or rankings:

```html run
<h3>Make tea</h3>
<ol>
  <li>Boil water</li>
  <li>Add the tea bag</li>
  <li>Wait three minutes</li>
</ol>

<ol start="5" reversed>
  <li>Five</li>
  <li>Four</li>
  <li>Three</li>
</ol>

<ol type="A">
  <li>Option A</li>
  <li>Option B</li>
</ol>
```

| Attribute | Effect |
|---|---|
| `start="5"` | Start counting at 5 |
| `reversed` | Count down |
| `type="A"` | Letters (`a`, `A`, `i`, `I` and `1` are possible) |

## Nested lists

Put a whole list inside an `<li>`:

```html run
<ul>
  <li>Fruit
    <ul>
      <li>Apples</li>
      <li>Pears</li>
    </ul>
  </li>
  <li>Vegetables
    <ol>
      <li>Carrots</li>
      <li>Leeks</li>
    </ol>
  </li>
</ul>
```

## Description lists

`<dl>` pairs terms (`<dt>`) with their descriptions (`<dd>`), like a glossary:

```html run
<dl>
  <dt>HTML</dt>
  <dd>The structure of a page.</dd>
  <dt>CSS</dt>
  <dd>The presentation of a page.</dd>
  <dt>JavaScript</dt>
  <dd>The behaviour of a page.</dd>
</dl>
```

## Lists for navigation

Menus are usually lists of links, which CSS then lays out in a row:

```html run
<nav>
  <ul>
    <li><a href="#home">Home</a></li>
    <li><a href="#about">About</a></li>
    <li><a href="#contact">Contact</a></li>
  </ul>
</nav>
```

```quiz
? Which element numbers its items?
- <ul>
* <ol>
- <dl>

? Which element is a list item in both `<ul>` and `<ol>`?
* <li>
- <item>
- <dt>

? How do you nest a list?
* Put the inner list inside an <li> of the outer list
- Put the inner list directly between two <li> elements
- Lists cannot be nested
```

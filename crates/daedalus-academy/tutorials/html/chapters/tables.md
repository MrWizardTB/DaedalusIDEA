# Tables

Tables show data in rows and columns. Use them for tabular data such as timetables, prices or results, never for page layout.

```html run
<table border="1">
  <tr>
    <th>Language</th>
    <th>Year</th>
  </tr>
  <tr>
    <td>Python</td>
    <td>1991</td>
  </tr>
  <tr>
    <td>Rust</td>
    <td>2015</td>
  </tr>
</table>
```

| Element | Meaning |
|---|---|
| `<table>` | The table |
| `<tr>` | A table row |
| `<th>` | A header cell (bold and centred by default) |
| `<td>` | A data cell |

The `border` attribute is only here to make the example readable; use CSS for borders in real pages.

## Head, body, foot and caption

Group rows into `<thead>`, `<tbody>` and `<tfoot>`, and title the table with `<caption>`:

```html run
<table border="1">
  <caption>Quarterly sales</caption>
  <thead>
    <tr><th>Quarter</th><th>Sales</th></tr>
  </thead>
  <tbody>
    <tr><td>Q1</td><td>120</td></tr>
    <tr><td>Q2</td><td>145</td></tr>
  </tbody>
  <tfoot>
    <tr><th>Total</th><td>265</td></tr>
  </tfoot>
</table>
```

## Spanning rows and columns

`colspan` and `rowspan` make a cell cover several columns or rows:

```html run
<table border="1">
  <tr>
    <th rowspan="2">Name</th>
    <th colspan="2">Score</th>
  </tr>
  <tr>
    <th>Round 1</th>
    <th>Round 2</th>
  </tr>
  <tr>
    <td>Ada</td><td>9</td><td>10</td>
  </tr>
</table>
```

## Accessible tables

- Use `<th>` for header cells, never bold `<td>`s.
- `scope="col"` or `scope="row"` on `<th>` says what the header labels.
- A `<caption>` tells everyone what the table is about.

```html run
<table border="1">
  <caption>Opening hours</caption>
  <tr><th scope="col">Day</th><th scope="col">Hours</th></tr>
  <tr><th scope="row">Monday</th><td>9:00–17:00</td></tr>
  <tr><th scope="row">Saturday</th><td>10:00–14:00</td></tr>
</table>
```

```quiz
? Which element is a header cell?
* <th>
- <td>
- <thead>

? How do you make a cell span three columns?
- span="3"
* colspan="3"
- columns="3"

? Should tables be used to lay out a page?
- Yes, it is the standard way
* No, only for tabular data; use CSS for layout
```

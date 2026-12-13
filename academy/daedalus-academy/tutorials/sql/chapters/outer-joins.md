# LEFT JOIN and Others

An inner join drops rows that have no partner. An **outer join** keeps them and fills the missing side with `NULL`.

## LEFT JOIN

`LEFT JOIN` keeps **every** row of the left table:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name, o.item, o.amount
FROM customers c
LEFT JOIN orders o ON o.customer_id = c.id
ORDER BY c.name;
```

```output
name  | item     | amount
------+----------+-------
Ada   | keyboard | 49.5
Ada   | monitor  | 189
Alan  | mouse    | 19.9
Grace | dock     | 120
Grace | laptop   | 1299
Linus | NULL     | NULL
```

Linus has no orders, so his order columns are `NULL`.

![LEFT JOIN keeps all left rows; unmatched ones get NULLs](images/left-join.svg)

## Finding rows with no match

A classic pattern: `LEFT JOIN`, then keep the rows where the right side is `NULL`:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name AS never_ordered
FROM customers c
LEFT JOIN orders o ON o.customer_id = c.id
WHERE o.id IS NULL;
```

```output
never_ordered
-------------
Linus
```

## Counting with zeros

With a `LEFT JOIN`, count a column from the right table: `count(o.id)` skips the `NULL`, so customers without orders get 0 instead of 1:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name, count(o.id) AS orders, COALESCE(sum(o.amount), 0) AS spent
FROM customers c
LEFT JOIN orders o ON o.customer_id = c.id
GROUP BY c.id
ORDER BY c.name;
```

```output
name  | orders | spent
------+--------+------
Ada   | 2      | 238.5
Alan  | 1      | 19.9
Grace | 2      | 1419
Linus | 0      | 0
```

## RIGHT and FULL joins

- `RIGHT JOIN` keeps every row of the right table.
- `FULL OUTER JOIN` keeps every row of both, so you also see the order for the missing customer 9.

SQLite supports both since version 3.39:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name, o.item
FROM customers c
FULL OUTER JOIN orders o ON o.customer_id = c.id
ORDER BY o.item;
```

```output
name  | item
------+---------
Linus | NULL
NULL  | cable
Grace | dock
Ada   | keyboard
Grace | laptop
Ada   | monitor
Alan  | mouse
```

## CROSS JOIN

`CROSS JOIN` pairs every row with every row: 3 sizes × 2 colours gives 6 combinations:

```sql run
CREATE TABLE sizes (size TEXT);
CREATE TABLE colours (colour TEXT);
INSERT INTO sizes VALUES ('S'), ('M'), ('L');
INSERT INTO colours VALUES ('red'), ('blue');

SELECT size, colour FROM sizes CROSS JOIN colours ORDER BY colour, size;
```

```output
size | colour
-----+-------
L    | blue
M    | blue
S    | blue
L    | red
M    | red
S    | red
```

```quiz
? In customers LEFT JOIN orders, which rows are always kept?
* All customers
- All orders
- Only matching pairs

? How do you list customers who never ordered?
- INNER JOIN with WHERE o.id IS NULL
* LEFT JOIN with WHERE o.id IS NULL
- CROSS JOIN

? Why use count(o.id) instead of count(*) after a LEFT JOIN?
* count(o.id) skips the NULL row, so customers without orders get 0
- count(*) is not allowed with joins
- count(o.id) is faster
```

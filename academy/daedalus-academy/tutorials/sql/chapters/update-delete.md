# UPDATE and DELETE

## UPDATE

`UPDATE` changes values in existing rows. The `WHERE` clause picks which rows:

```sql run
CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT, price REAL, stock INTEGER);
INSERT INTO products (name, price, stock) VALUES
  ('tea', 2.50, 40), ('coffee', 3.20, 0), ('jam', 4.00, 12);

UPDATE products SET price = 2.75 WHERE name = 'tea';
UPDATE products SET price = round(price * 1.10, 2), stock = stock + 10 WHERE stock < 20;

SELECT * FROM products;
```

```output
id | name   | price | stock
---+--------+-------+------
1  | tea    | 2.75  | 40
2  | coffee | 3.52  | 10
3  | jam    | 4.4   | 22
```

> **Without `WHERE`, `UPDATE` changes every row in the table.** Before running an `UPDATE` or `DELETE` on real data, run a `SELECT` with the same `WHERE` to see which rows it will touch.

## DELETE

`DELETE FROM` removes rows. The same warning applies: no `WHERE` means every row.

```sql run
CREATE TABLE sessions (id INTEGER PRIMARY KEY, user TEXT, expires TEXT);
INSERT INTO sessions (user, expires) VALUES
  ('ada', '2026-01-01'), ('alan', '2027-06-01'), ('grace', '2025-12-31');

DELETE FROM sessions WHERE expires < '2026-06-01';
SELECT * FROM sessions;
```

```output
id | user | expires
---+------+-----------
2  | alan | 2027-06-01
```

## Updating from another table

A subquery can supply the new value:

```sql run
CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT, price REAL);
CREATE TABLE new_prices (name TEXT, price REAL);
INSERT INTO products (name, price) VALUES ('tea', 2.5), ('jam', 4.0), ('honey', 6.0);
INSERT INTO new_prices VALUES ('tea', 2.9), ('honey', 6.5);

UPDATE products
SET price = (SELECT n.price FROM new_prices n WHERE n.name = products.name)
WHERE name IN (SELECT name FROM new_prices);

SELECT name, price FROM products;
```

```output
name  | price
------+------
tea   | 2.9
jam   | 4
honey | 6.5
```

## Upsert

"Insert, or update if it already exists" is called an *upsert*. SQLite and PostgreSQL write it with `ON CONFLICT`:

```sql run
CREATE TABLE stock (item TEXT PRIMARY KEY, qty INTEGER);
INSERT INTO stock VALUES ('tea', 5);

INSERT INTO stock (item, qty) VALUES ('tea', 3), ('jam', 2)
ON CONFLICT (item) DO UPDATE SET qty = qty + excluded.qty;

SELECT * FROM stock ORDER BY item;
```

```output
item | qty
-----+----
jam  | 2
tea  | 8
```

`excluded` is the row that could not be inserted. MySQL writes the same idea as `ON DUPLICATE KEY UPDATE`.

```quiz
? What does `UPDATE products SET price = 0;` do?
- Nothing, WHERE is required
* Sets the price of every product to 0
- Sets the price of the first product

? What is a safe habit before running a DELETE?
* Run a SELECT with the same WHERE to see the rows it will remove
- Always add LIMIT 1
- Drop the table first

? In ON CONFLICT … DO UPDATE, what is `excluded`?
- The row that was deleted
* The row that could not be inserted because of the conflict
- A table of removed rows
```

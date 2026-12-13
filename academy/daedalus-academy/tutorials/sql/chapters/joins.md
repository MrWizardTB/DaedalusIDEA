# INNER JOIN

Good database design keeps each fact in one place. Customers live in one table, orders in another, and each order points to its customer with a `customer_id`. A **join** puts them back together.

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT * FROM customers;
SELECT * FROM orders;
```

```output
id | name  | city
---+-------+-----------
1  | Ada   | London
2  | Alan  | Manchester
3  | Grace | New York
4  | Linus | Helsinki
id | customer_id | item     | amount
---+-------------+----------+-------
1  | 1           | keyboard | 49.5
2  | 1           | monitor  | 189
3  | 2           | mouse    | 19.9
4  | 3           | laptop   | 1299
5  | 3           | dock     | 120
6  | 9           | cable    | 7.5
```

Order 6 points to customer 9, who does not exist, and Linus has no orders. Watch what happens to them.

## INNER JOIN

`INNER JOIN … ON` pairs every row of one table with the rows of the other that match the condition. Rows without a partner are left out:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT customers.name, orders.item, orders.amount
FROM orders
INNER JOIN customers ON customers.id = orders.customer_id
ORDER BY customers.name, orders.item;
```

```output
name  | item     | amount
------+----------+-------
Ada   | keyboard | 49.5
Ada   | monitor  | 189
Alan  | mouse    | 19.9
Grace | dock     | 120
Grace | laptop   | 1299
```

![INNER JOIN keeps only the matching pairs](images/inner-join.svg)

## Table aliases

Short aliases keep join queries readable. `JOIN` on its own means `INNER JOIN`:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name, c.city, o.item
FROM customers AS c
JOIN orders AS o ON o.customer_id = c.id
WHERE o.amount > 100;
```

```output
name  | city     | item
------+----------+--------
Ada   | London   | monitor
Grace | New York | laptop
Grace | New York | dock
```

## Joins and grouping

Join first, then group, to get one row per customer:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT c.name, count(*) AS orders, sum(o.amount) AS spent
FROM customers c
JOIN orders o ON o.customer_id = c.id
GROUP BY c.id
ORDER BY spent DESC;
```

```output
name  | orders | spent
------+--------+------
Grace | 2      | 1419
Ada   | 2      | 238.5
Alan  | 1      | 19.9
```

## Joining more tables

Each extra table needs its own `JOIN … ON`:

```sql
SELECT c.name, p.title, oi.quantity
FROM orders o
JOIN customers c ON c.id = o.customer_id
JOIN order_items oi ON oi.order_id = o.id
JOIN products p ON p.id = oi.product_id;
```

```quiz
? What happens to customers without orders in an INNER JOIN?
- They appear with NULL orders
* They are left out
- The query fails

? What does the ON clause say?
* Which rows of the two tables belong together
- Which columns to show
- How to sort the result

? What does a plain JOIN mean?
* INNER JOIN
- LEFT JOIN
- CROSS JOIN
```

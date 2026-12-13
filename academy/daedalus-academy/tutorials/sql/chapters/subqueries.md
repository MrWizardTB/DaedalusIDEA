# Subqueries

A **subquery** is a `SELECT` inside another statement, in brackets. Its result is used like a value, a list or a table.

## A single value

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

-- who earns more than the average?
SELECT name, salary
FROM employees
WHERE salary > (SELECT avg(salary) FROM employees)
ORDER BY salary DESC;
```

```output
name  | salary
------+-------
Grace | 9900
Ada   | 9500
Alan  | 8700
```

The inner query runs first and returns one number, then the outer query uses it.

## A list with IN

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT name FROM customers
WHERE id IN (SELECT customer_id FROM orders WHERE amount > 100);
```

```output
name
-----
Ada
Grace
```

## A table in FROM

A subquery in `FROM` acts as a temporary table, and must have an alias:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT dept, avg_salary
FROM (
  SELECT dept, avg(salary) AS avg_salary FROM employees GROUP BY dept
) AS d
WHERE avg_salary > 7000;
```

```output
dept        | avg_salary
------------+------------------
Engineering | 8666.666666666666
Research    | 9900
```

## Correlated subqueries

A *correlated* subquery refers to the outer row, so it runs once for each row:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

-- the best-paid person in each department
SELECT e.dept, e.name, e.salary
FROM employees e
WHERE e.salary = (
  SELECT max(salary) FROM employees WHERE dept = e.dept
)
ORDER BY e.dept;
```

```output
dept        | name    | salary
------------+---------+-------
Engineering | Ada     | 9500
Research    | Grace   | 9900
Sales       | Barbara | 6100
```

## EXISTS

`EXISTS (subquery)` is true when the subquery returns at least one row:

```sql run
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, city TEXT);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, item TEXT, amount REAL);
INSERT INTO customers (id, name, city) VALUES
  (1, 'Ada', 'London'), (2, 'Alan', 'Manchester'), (3, 'Grace', 'New York'), (4, 'Linus', 'Helsinki');
INSERT INTO orders (customer_id, item, amount) VALUES
  (1, 'keyboard', 49.5), (1, 'monitor', 189.0), (2, 'mouse', 19.9),
  (3, 'laptop', 1299.0), (3, 'dock', 120.0), (9, 'cable', 7.5);

SELECT name FROM customers c
WHERE NOT EXISTS (SELECT 1 FROM orders o WHERE o.customer_id = c.id);
```

```output
name
-----
Linus
```

Joins and subqueries can often express the same question. Pick whichever reads more clearly; databases usually optimise both well.

```quiz
? What must a subquery used with > return?
* A single value
- A list of values
- A whole table

? What is special about a correlated subquery?
- It runs only once
* It refers to the outer query's current row
- It must use EXISTS

? What does a subquery in FROM need in most databases?
- An index
* An alias
- A LIMIT
```

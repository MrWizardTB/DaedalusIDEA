# Sorting and Limiting

Without `ORDER BY`, a database returns rows in no particular order. When the order matters, always ask for it.

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, salary FROM employees ORDER BY salary DESC;
```

```output
name    | salary
--------+-------
Grace   | 9900
Ada     | 9500
Alan    | 8700
Linus   | 7800
Barbara | 6100
Ken     | 5800
```

`ASC` (ascending, the default) sorts smallest first; `DESC` sorts largest first.

## Several sort keys

When the first key ties, the second one decides:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT dept, name, salary FROM employees ORDER BY dept, salary DESC;
```

```output
dept        | name    | salary
------------+---------+-------
Engineering | Ada     | 9500
Engineering | Alan    | 8700
Engineering | Linus   | 7800
Research    | Grace   | 9900
Sales       | Barbara | 6100
Sales       | Ken     | 5800
```

## LIMIT and OFFSET

`LIMIT n` keeps the first `n` rows of the sorted result. `OFFSET k` skips `k` rows first, which is how simple pagination works:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

-- the three best paid
SELECT name, salary FROM employees ORDER BY salary DESC LIMIT 3;

-- page 2, two rows per page
SELECT name FROM employees ORDER BY name LIMIT 2 OFFSET 2;
```

```output
name  | salary
------+-------
Grace | 9900
Ada   | 9500
Alan  | 8700
name
-------
Barbara
Grace
```

`LIMIT` is the syntax of SQLite, PostgreSQL and MySQL. SQL Server writes `SELECT TOP 3 …`, and standard SQL has `FETCH FIRST 3 ROWS ONLY`.

## Sorting by an expression

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, length(name) AS letters
FROM employees
ORDER BY letters DESC, name;
```

```output
name    | letters
--------+--------
Barbara | 7
Grace   | 5
Linus   | 5
Alan    | 4
Ada     | 3
Ken     | 3
```

Unlike `WHERE`, `ORDER BY` runs after `SELECT`, so it *can* use aliases such as `letters`.

```quiz
? What order do rows come back in without ORDER BY?
- Insertion order, always
- Alphabetical order
* No guaranteed order

? Which query returns the two lowest salaries?
* ORDER BY salary LIMIT 2
- ORDER BY salary DESC LIMIT 2
- LIMIT 2 ORDER BY salary

? What does OFFSET 4 do?
- Returns 4 rows
* Skips the first 4 rows
- Starts counting from 4
```

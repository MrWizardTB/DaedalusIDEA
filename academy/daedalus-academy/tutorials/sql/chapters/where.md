# Filtering with WHERE

`WHERE` keeps only the rows for which a condition is true.

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, salary FROM employees WHERE salary > 8000;
```

```output
name  | salary
------+-------
Ada   | 9500
Alan  | 8700
Grace | 9900
```

## Comparison operators

| Operator | Meaning |
|---|---|
| `=` | equal (one `=`, not two) |
| `<>` or `!=` | not equal |
| `<` `<=` `>` `>=` | ordering |
| `BETWEEN a AND b` | in a range, both ends included |
| `IN (…)` | equal to one of a list |
| `LIKE` | matches a text pattern |
| `IS NULL` | has no value |

## AND, OR, NOT

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, dept, salary FROM employees
WHERE dept = 'Engineering' AND salary >= 8000;

SELECT name, dept FROM employees
WHERE dept = 'Sales' OR hired < '2018-01-01';
```

```output
name | dept        | salary
-----+-------------+-------
Ada  | Engineering | 9500
Alan | Engineering | 8700
name    | dept
--------+---------
Grace   | Research
Barbara | Sales
Ken     | Sales
```

`AND` binds more tightly than `OR`. When you mix them, use brackets to say what you mean: `WHERE (a OR b) AND c`.

## IN and BETWEEN

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name FROM employees WHERE dept IN ('Research', 'Sales');
SELECT name, salary FROM employees WHERE salary BETWEEN 6000 AND 8800;
```

```output
name
-------
Grace
Barbara
Ken
name    | salary
--------+-------
Alan    | 8700
Linus   | 7800
Barbara | 6100
```

## LIKE patterns

In `LIKE`, `%` matches any number of characters and `_` matches exactly one:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name FROM employees WHERE name LIKE 'A%';    -- starts with A
SELECT name FROM employees WHERE name LIKE '%a';    -- ends with a
SELECT name FROM employees WHERE name LIKE '_e%';   -- second letter e
```

```output
name
----
Ada
Alan
name
-------
Ada
Barbara
name
----
Ken
```

In SQLite, `LIKE` ignores case for English letters. In PostgreSQL it is case-sensitive, and `ILIKE` ignores case.

## Dates as text

The `hired` column stores dates as `'YYYY-MM-DD'` text. In that format, text order is date order, so comparisons work:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, hired FROM employees WHERE hired >= '2021-01-01';
```

```output
name  | hired
------+-----------
Alan  | 2021-07-15
Linus | 2023-02-20
Ken   | 2022-06-30
```

```quiz
? Which operator tests for equality in SQL?
* =
- ==
- ===

? Does `BETWEEN 6000 AND 8800` include 8800?
* Yes, both ends are included
- No
- Only for integers

? Which pattern matches names that start with A?
- '%A'
* 'A%'
- '_A'
```

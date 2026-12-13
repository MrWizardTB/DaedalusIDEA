# Expressions and Functions

SQL can compute values in any part of a query.

## Arithmetic

```sql run
SELECT 7 + 3 AS sum, 7 / 2 AS int_div, 7 / 2.0 AS real_div, 7 % 3 AS remainder;
```

```output
sum | int_div | real_div | remainder
----+---------+----------+----------
10  | 3       | 3.5      | 1
```

As in many languages, dividing two integers gives an integer. Write `2.0` or use `CAST(x AS REAL)` for a decimal result.

## Text functions

```sql run
SELECT
  upper('maze')             AS up,
  length('labyrinth')       AS len,
  substr('labyrinth', 1, 4) AS first4,
  replace('a-b-c', '-', '+') AS replaced,
  trim('  hi  ')            AS trimmed,
  'Ada' || ' ' || 'Lovelace' AS joined;
```

```output
up   | len | first4 | replaced | trimmed | joined
-----+-----+--------+----------+---------+-------------
MAZE | 9   | laby   | a+b+c    | hi      | Ada Lovelace
```

`||` joins text in SQLite, PostgreSQL and Oracle. MySQL uses `CONCAT(a, b)`.

## Numbers

```sql run
SELECT round(3.14159, 2) AS rounded, abs(-5) AS absolute, max(3, 9, 4) AS biggest,
       CAST('42' AS INTEGER) + 1 AS converted;
```

```output
rounded | absolute | biggest | converted
--------+----------+---------+----------
3.14    | 5        | 9       | 43
```

## CASE

`CASE` is SQL's if/else. It returns the value of the first `WHEN` that is true:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, salary,
  CASE
    WHEN salary >= 9000 THEN 'senior'
    WHEN salary >= 7000 THEN 'mid'
    ELSE 'junior'
  END AS band
FROM employees
ORDER BY salary DESC;
```

```output
name    | salary | band
--------+--------+-------
Grace   | 9900   | senior
Ada     | 9500   | senior
Alan    | 8700   | mid
Linus   | 7800   | mid
Barbara | 6100   | junior
Ken     | 5800   | junior
```

## Dates

SQLite stores dates as text and has functions to work with them. Other databases have real `DATE` types, and their function names differ:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, hired,
       strftime('%Y', hired) AS year,
       date(hired, '+1 year') AS first_anniversary
FROM employees
WHERE dept = 'Sales';
```

```output
name    | hired      | year | first_anniversary
--------+------------+------+------------------
Barbara | 2020-11-05 | 2020 | 2021-11-05
Ken     | 2022-06-30 | 2022 | 2023-06-30
```

```quiz
? What is `7 / 2` in SQLite?
- 3.5
* 3
- 4

? Which operator joins text in SQLite and PostgreSQL?
- +
- &
* ||

? What does CASE return when no WHEN matches and there is no ELSE?
- 0
* NULL
- An error
```

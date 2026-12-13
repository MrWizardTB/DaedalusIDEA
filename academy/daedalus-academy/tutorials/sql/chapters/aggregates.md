# Aggregate Functions

An aggregate function turns many rows into one value.

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT count(*)    AS people,
       sum(salary) AS payroll,
       avg(salary) AS average,
       min(salary) AS lowest,
       max(salary) AS highest
FROM employees;
```

```output
people | payroll | average           | lowest | highest
-------+---------+-------------------+--------+--------
6      | 47800   | 7966.666666666667 | 5800   | 9900
```

| Function | Returns |
|---|---|
| `count(*)` | the number of rows |
| `count(col)` | the number of non-NULL values in `col` |
| `count(DISTINCT col)` | the number of different values |
| `sum`, `avg` | total and mean |
| `min`, `max` | smallest and largest (also for text and dates) |

## Aggregates with WHERE

`WHERE` filters rows *before* they are aggregated:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT count(*) AS engineers, round(avg(salary), 1) AS avg_salary
FROM employees
WHERE dept = 'Engineering';

SELECT count(DISTINCT dept) AS departments, min(hired) AS first_hire FROM employees;
```

```output
engineers | avg_salary
----------+-----------
3         | 8666.7
departments | first_hire
------------+-----------
3           | 2016-01-10
```

## Mixing aggregates and columns

A query that aggregates returns one row, so asking for an ordinary column next to an aggregate does not make sense: *which* name should be shown next to the total?

```sql
SELECT name, max(salary) FROM employees;   -- which name?
```

PostgreSQL rejects this. SQLite allows it and picks a row, which is easy to misread. To get one value per group, use `GROUP BY` (next chapter); to find the row with the highest salary, sort and limit:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, salary FROM employees ORDER BY salary DESC LIMIT 1;
```

```output
name  | salary
------+-------
Grace | 9900
```

## group_concat

SQLite's `group_concat` joins values into one string. PostgreSQL calls it `string_agg`:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT group_concat(name, ', ') AS sales_team FROM employees WHERE dept = 'Sales';
```

```output
sales_team
------------
Barbara, Ken
```

```quiz
? What is the difference between count(*) and count(phone)?
* count(*) counts all rows; count(phone) skips rows where phone is NULL
- There is none
- count(phone) counts distinct phones

? When is WHERE applied in an aggregate query?
* Before the rows are aggregated
- After the aggregate is computed
- Only with GROUP BY

? How do you get the name of the best-paid employee?
- SELECT name, max(salary) FROM employees
* SELECT name FROM employees ORDER BY salary DESC LIMIT 1
- SELECT max(name) FROM employees
```

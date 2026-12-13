# CTEs and Window Functions

## Common table expressions

`WITH name AS (query)` defines a named, temporary result that the main query can use. A **CTE** reads top to bottom, which makes long queries much easier to follow than nested subqueries:

```sql run
CREATE TABLE sales (rep TEXT, region TEXT, amount INTEGER);
INSERT INTO sales VALUES
  ('Ada', 'North', 500), ('Ada', 'North', 300), ('Alan', 'North', 650),
  ('Grace', 'South', 900), ('Linus', 'South', 200), ('Linus', 'South', 150);

WITH rep_totals AS (
  SELECT rep, region, sum(amount) AS total
  FROM sales
  GROUP BY rep, region
),
region_avg AS (
  SELECT region, avg(total) AS avg_total FROM rep_totals GROUP BY region
)
SELECT r.rep, r.region, r.total
FROM rep_totals r
JOIN region_avg a ON a.region = r.region
WHERE r.total > a.avg_total;
```

```output
rep   | region | total
------+--------+------
Ada   | North  | 800
Grace | South  | 900
```

## Recursive CTEs

A recursive CTE refers to itself. It is how SQL walks trees such as org charts or folders, or generates series:

```sql run
WITH RECURSIVE counter(n) AS (
  SELECT 1
  UNION ALL
  SELECT n + 1 FROM counter WHERE n < 5
)
SELECT group_concat(n, ' ') AS numbers FROM counter;
```

```output
numbers
---------
1 2 3 4 5
```

```sql run
CREATE TABLE staff (id INTEGER, name TEXT, manager_id INTEGER);
INSERT INTO staff VALUES (1, 'Grace', NULL), (2, 'Ada', 1), (3, 'Alan', 1), (4, 'Linus', 2);

WITH RECURSIVE chain(id, name, level) AS (
  SELECT id, name, 0 FROM staff WHERE manager_id IS NULL
  UNION ALL
  SELECT s.id, s.name, c.level + 1
  FROM staff s JOIN chain c ON s.manager_id = c.id
)
SELECT substr('        ', 1, level * 2) || name AS org_chart FROM chain ORDER BY level, name;
```

```output
org_chart
---------
Grace
  Ada
  Alan
    Linus
```

## Window functions

An aggregate with `GROUP BY` squeezes many rows into one. A **window function** computes across related rows but keeps every row. `OVER (…)` defines the window:

![A window function adds a value to every row instead of collapsing them](images/window.svg)

```sql run
CREATE TABLE sales (rep TEXT, region TEXT, amount INTEGER);
INSERT INTO sales VALUES
  ('Ada', 'North', 800), ('Alan', 'North', 650), ('Bea', 'North', 650),
  ('Grace', 'South', 900), ('Linus', 'South', 350);

SELECT rep, region, amount,
  sum(amount)  OVER (PARTITION BY region) AS region_total,
  rank()       OVER (PARTITION BY region ORDER BY amount DESC) AS rank_in_region,
  row_number() OVER (ORDER BY amount DESC, rep) AS overall
FROM sales
ORDER BY region, amount DESC, rep;
```

```output
rep   | region | amount | region_total | rank_in_region | overall
------+--------+--------+--------------+----------------+--------
Ada   | North  | 800    | 2100         | 1              | 2
Alan  | North  | 650    | 2100         | 2              | 3
Bea   | North  | 650    | 2100         | 2              | 4
Grace | South  | 900    | 1250         | 1              | 1
Linus | South  | 350    | 1250         | 2              | 5
```

- `PARTITION BY` splits rows into groups (like `GROUP BY`, without collapsing them).
- `rank()` gives ties the same rank and skips the next; `row_number()` always counts 1, 2, 3.

## Running totals and previous rows

```sql run
CREATE TABLE daily (day TEXT, visitors INTEGER);
INSERT INTO daily VALUES
  ('2026-12-01', 120), ('2026-12-02', 150), ('2026-12-03', 90), ('2026-12-04', 200);

SELECT day, visitors,
  sum(visitors) OVER (ORDER BY day) AS running_total,
  visitors - lag(visitors) OVER (ORDER BY day) AS change
FROM daily;
```

```output
day        | visitors | running_total | change
-----------+----------+---------------+-------
2026-12-01 | 120      | 120           | NULL
2026-12-02 | 150      | 270           | 30
2026-12-03 | 90       | 360           | -60
2026-12-04 | 200      | 560           | 110
```

`lag` reads a value from the previous row (and `lead` from the next). The first row has no previous one, so its change is `NULL`.

```quiz
? What is the main difference between GROUP BY and a window function?
* A window function keeps every row; GROUP BY collapses each group into one
- Window functions cannot use sum
- GROUP BY is faster in every case

? Two reps tie for first place. What do rank() and row_number() give them?
- rank: 1, 2; row_number: 1, 1
* rank: 1, 1; row_number: 1, 2
- Both give 1, 1

? What makes a CTE recursive?
- It uses GROUP BY
* It refers to itself (WITH RECURSIVE)
- It has more than one SELECT
```

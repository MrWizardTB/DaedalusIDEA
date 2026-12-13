# Transactions

A **transaction** groups several statements into one unit: either all of them take effect, or none do. The classic example is a bank transfer, where taking money from one account and adding it to another must never half-happen.

```sql run
CREATE TABLE accounts (name TEXT PRIMARY KEY, balance INTEGER);
INSERT INTO accounts VALUES ('ada', 100), ('alan', 50);

BEGIN;
UPDATE accounts SET balance = balance - 30 WHERE name = 'ada';
UPDATE accounts SET balance = balance + 30 WHERE name = 'alan';
COMMIT;

SELECT * FROM accounts;
```

```output
name | balance
-----+--------
ada  | 70
alan | 80
```

## ROLLBACK

`ROLLBACK` throws away everything since `BEGIN`:

```sql run
CREATE TABLE accounts (name TEXT PRIMARY KEY, balance INTEGER);
INSERT INTO accounts VALUES ('ada', 100), ('alan', 50);

BEGIN;
UPDATE accounts SET balance = balance - 500 WHERE name = 'ada';
SELECT name, balance AS during FROM accounts WHERE name = 'ada';
ROLLBACK;   -- the balance would be negative: undo it

SELECT name, balance AS after FROM accounts;
```

```output
name | during
-----+-------
ada  | -400
name | after
-----+------
ada  | 100
alan | 50
```

In an application you would check the balance (or let a `CHECK (balance >= 0)` constraint fail), and roll back when something goes wrong.

## ACID

Transactions give four guarantees, known as **ACID**:

| Letter | Means |
|---|---|
| **A**tomic | all statements happen, or none |
| **C**onsistent | constraints hold before and after |
| **I**solated | other connections do not see half-finished work |
| **D**urable | once committed, the change survives a crash |

## Savepoints

A savepoint marks a spot inside a transaction that you can roll back to without losing everything:

```sql run
CREATE TABLE log (msg TEXT);

BEGIN;
INSERT INTO log VALUES ('step 1');
SAVEPOINT before_step2;
INSERT INTO log VALUES ('step 2 (bad)');
ROLLBACK TO before_step2;
INSERT INTO log VALUES ('step 2 (retried)');
COMMIT;

SELECT * FROM log;
```

```output
msg
----------------
step 1
step 2 (retried)
```

## Autocommit

Outside `BEGIN … COMMIT`, each statement is its own transaction and is committed at once. Wrapping many inserts in one transaction is also much faster, because the database writes to disk once instead of once per statement.

```quiz
? What does ROLLBACK do?
* Undoes every change made since BEGIN
- Undoes only the last statement
- Restores yesterday's backup

? What does the A in ACID stand for?
- Available
* Atomic
- Accurate

? Why is inserting 1000 rows inside one transaction faster?
- Transactions skip constraints
* The database commits to disk once instead of 1000 times
- Inserts are batched into one row
```

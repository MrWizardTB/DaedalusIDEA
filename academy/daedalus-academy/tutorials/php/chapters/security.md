# Databases and Security

## PDO and prepared statements

PHP talks to databases through **PDO**, one interface for MySQL, PostgreSQL, SQLite and others. The single most important rule: never paste user input into SQL. Use a **prepared statement** with placeholders, and the database treats the input as data, never as SQL:

```php
<?php
$pdo = new PDO('mysql:host=localhost;dbname=shop;charset=utf8mb4', 'app', $password, [
    PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
    PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
]);

// WRONG: "' OR '1'='1" in $email returns every user
// $pdo->query("SELECT * FROM users WHERE email = '$email'");

// RIGHT
$stmt = $pdo->prepare('SELECT id, name FROM users WHERE email = :email');
$stmt->execute(['email' => $email]);
$user = $stmt->fetch();
```

![Pasted input becomes SQL; a placeholder keeps it as data](images/injection.svg)

## Why pasting is dangerous

This example only builds strings, so you can see what the database would receive:

```php run
<?php
$email = "x' OR '1'='1";
$unsafe = "SELECT * FROM users WHERE email = '$email'";
echo $unsafe, "\n";
echo "→ the WHERE clause is now always true\n";
```

```output
SELECT * FROM users WHERE email = 'x' OR '1'='1'
→ the WHERE clause is now always true
```

## Passwords

Never store passwords as plain text, or with fast hashes like MD5 or SHA-1. `password_hash` uses a slow, salted algorithm, and `password_verify` checks a login:

```php run
<?php
$hash = password_hash("correct horse battery staple", PASSWORD_DEFAULT);
echo str_starts_with($hash, '$2y$') || str_starts_with($hash, '$argon') ? "hashed\n" : "?\n";
var_dump(password_verify("correct horse battery staple", $hash));
var_dump(password_verify("wrong guess", $hash));
```

```output
hashed
bool(true)
bool(false)
```

Each call produces a different hash, because the salt is random, but `password_verify` still recognises the right password.

## Validating input

`filter_var` checks common formats:

```php run
<?php
var_dump(filter_var("ada@example.com", FILTER_VALIDATE_EMAIL));
var_dump(filter_var("not an email", FILTER_VALIDATE_EMAIL));
var_dump(filter_var("42", FILTER_VALIDATE_INT, ["options" => ["min_range" => 1, "max_range" => 100]]));
var_dump(filter_var("420", FILTER_VALIDATE_INT, ["options" => ["min_range" => 1, "max_range" => 100]]));
```

```output
string(15) "ada@example.com"
bool(false)
int(42)
bool(false)
```

## Random tokens

For tokens (password resets, CSRF protection) use `random_bytes`, never `rand()`:

```php run
<?php
$token = bin2hex(random_bytes(16));
echo strlen($token), " hex characters\n";
var_dump(hash_equals($token, $token));   // constant-time comparison
```

```output
32 hex characters
bool(true)
```

## Checklist

| Threat | Defence |
|---|---|
| SQL injection | prepared statements |
| cross-site scripting | `htmlspecialchars` on all output |
| stolen passwords | `password_hash` / `password_verify` |
| cross-site request forgery | a random token in every form, checked on submit |
| guessable tokens | `random_bytes` |

```quiz
? What protects against SQL injection?
- htmlspecialchars
* Prepared statements with placeholders
- md5()

? Which function should store passwords?
- md5
- sha1
* password_hash

? Why does password_hash give a different result each time?
* It adds a random salt
- It is broken
- It includes the time of day
```

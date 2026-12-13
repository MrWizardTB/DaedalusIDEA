# Conditions and match

## if, elseif, else

```php run
<?php
$score = 78;
if ($score >= 90) {
    $grade = "A";
} elseif ($score >= 80) {
    $grade = "B";
} elseif ($score >= 70) {
    $grade = "C";
} else {
    $grade = "F";
}
echo $grade, "\n";

echo $score >= 50 ? "pass\n" : "fail\n";
```

```output
C
pass
```

## switch

`switch` compares with `==` and falls through without `break`:

```php run
<?php
$day = "sat";
switch ($day) {
    case "sat":
    case "sun":
        echo "weekend\n";
        break;
    default:
        echo "weekday\n";
}
```

```output
weekend
```

## match

PHP 8's `match` is usually the better choice. It is an expression that returns a value, compares strictly with `===`, never falls through, and throws an error if nothing matches:

```php run
<?php
$code = 404;
$message = match ($code) {
    200, 201 => "OK",
    301, 302 => "Redirect",
    404 => "Not Found",
    default => "Unknown",
};
echo $message, "\n";

$age = 25;
$group = match (true) {
    $age < 13 => "child",
    $age < 20 => "teen",
    default => "adult",
};
echo $group, "\n";
```

```output
Not Found
adult
```

## Strictness matters

```php run
<?php
$value = "1";
echo match ($value) {
    1 => "the integer one",
    "1" => "the string one",
}, "\n";

try {
    echo match (99) { 1 => "one" };
} catch (\UnhandledMatchError $e) {
    echo "no arm matched: ", $e->getMessage(), "\n";
}
```

```output
the string one
no arm matched: Unhandled match case 99
```

```quiz
? How does match compare values?
- With ==
* With === (strict)
- With strcmp

? What happens when no arm of a match matches and there is no default?
- It returns null
* An UnhandledMatchError is thrown
- The first arm is used

? Does switch fall through without break?
* Yes
- No
- Only for strings
```

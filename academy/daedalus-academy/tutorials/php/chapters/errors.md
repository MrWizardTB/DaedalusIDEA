# Errors and Exceptions

Modern PHP reports problems by **throwing** objects that implement `Throwable`. Catch them with `try`/`catch`; `finally` always runs.

```php run
<?php
function divide(int $a, int $b): float
{
    if ($b === 0) {
        throw new DivisionByZeroError("cannot divide $a by zero");
    }
    return $a / $b;
}

try {
    echo divide(10, 4), "\n";
    echo divide(1, 0), "\n";
} catch (DivisionByZeroError $e) {
    echo "Error: ", $e->getMessage(), "\n";
} finally {
    echo "finally runs\n";
}
```

```output
2.5
Error: cannot divide 1 by zero
finally runs
```

## Exception and Error

![The Throwable family](images/throwable.svg)

- `Exception` and its subclasses are for problems your code expects and may handle: invalid input, a missing file, a failed request.
- `Error` and its subclasses (`TypeError`, `ValueError`, `DivisionByZeroError`) usually mean a bug.
- Catch `Throwable` to catch both, for example at the very top of an application to log anything unexpected.

```php run
<?php
declare(strict_types=1);

function half(int $n): int { return intdiv($n, 2); }

try {
    echo half("ten");
} catch (TypeError $e) {
    echo "TypeError caught\n";
}

try {
    echo str_repeat("x", -1);
} catch (ValueError $e) {
    echo "ValueError: ", $e->getMessage(), "\n";
}
```

```output
TypeError caught
ValueError: str_repeat(): Argument #2 ($times) must be greater than or equal to 0
```

## Your own exceptions

```php run
<?php
class InsufficientFundsException extends RuntimeException
{
    public function __construct(public readonly float $shortBy)
    {
        parent::__construct(sprintf("short by %.2f", $shortBy));
    }
}

function withdraw(float $balance, float $amount): float
{
    if ($amount > $balance) {
        throw new InsufficientFundsException($amount - $balance);
    }
    return $balance - $amount;
}

try {
    echo withdraw(100, 30), "\n";
    withdraw(100, 130);
} catch (InsufficientFundsException $e) {
    echo "Refused: ", $e->getMessage(), " (", $e->shortBy, ")\n";
}
```

```output
70
Refused: short by 30.00 (30)
```

## Several types in one catch

```php run
<?php
function parse(string $json): array
{
    return json_decode($json, true, flags: JSON_THROW_ON_ERROR);
}

foreach (['{"ok":true}', '{broken'] as $input) {
    try {
        $data = parse($input);
        echo "parsed ", count($data), " key(s)\n";
    } catch (JsonException | ValueError $e) {
        echo "bad input: ", $e->getMessage(), "\n";
    }
}
```

```output
parsed 1 key(s)
bad input: Syntax error
```

## Warnings

Some older functions still return `false` and emit a *warning* instead of throwing (for example `file_get_contents` on a missing file). Always check their return value.

```quiz
? Which block always runs, whether or not an exception was thrown?
- catch
* finally
- else

? Which kind of Throwable usually means a bug, such as a wrong argument type?
- Exception
* Error
- Warning

? How do you catch two exception types in one block?
* catch (A | B $e)
- catch (A, B $e)
- catch (A && B $e)
```

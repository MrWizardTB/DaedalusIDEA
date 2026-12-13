# Classes and Objects

```php run
<?php
declare(strict_types=1);

class BankAccount
{
    private float $balance = 0.0;

    public function __construct(
        public readonly string $owner,      // constructor property promotion
    ) {}

    public function deposit(float $amount): void
    {
        if ($amount <= 0) {
            throw new InvalidArgumentException("amount must be positive");
        }
        $this->balance += $amount;
    }

    public function getBalance(): float
    {
        return $this->balance;
    }
}

$acc = new BankAccount("Ada");
$acc->deposit(50);
$acc->deposit(25.5);
echo $acc->owner, ": ", $acc->getBalance(), "\n";
```

```output
Ada: 75.5
```

- `new` creates an object; `->` reaches its properties and methods.
- `$this` is the object a method was called on.
- **Constructor promotion** (`public readonly string $owner` in the constructor) declares and sets a property in one place.
- `private` members are only visible inside the class; `public` ones everywhere; `protected` ones in the class and its subclasses.

## Objects are handles

Assigning an object does not copy it: both variables refer to the same object. Use `clone` for a copy:

```php run
<?php
class Point
{
    public function __construct(public int $x = 0, public int $y = 0) {}
}

$a = new Point(1, 2);
$b = $a;          // same object
$b->x = 99;
$c = clone $a;    // a separate copy
$c->y = -1;
echo "$a->x $a->y / $c->x $c->y\n";
```

```output
99 2 / 99 -1
```

![Two variables, one object; clone makes a second object](images/object-handles.svg)

## Static members and constants

```php run
<?php
class Temperature
{
    public const ABSOLUTE_ZERO = -273.15;
    private static int $conversions = 0;

    public static function toFahrenheit(float $c): float
    {
        self::$conversions++;
        return $c * 9 / 5 + 32;
    }

    public static function count(): int
    {
        return self::$conversions;
    }
}

echo Temperature::toFahrenheit(100), "\n";
echo Temperature::toFahrenheit(0), "\n";
echo Temperature::ABSOLUTE_ZERO, " ", Temperature::count(), "\n";
```

```output
212
32
-273.15 2
```

## Magic methods

Methods that start with `__` are called by PHP itself. `__toString` controls how an object turns into a string:

```php run
<?php
class Money
{
    public function __construct(private int $cents) {}

    public function __toString(): string
    {
        return sprintf("$%d.%02d", intdiv($this->cents, 100), $this->cents % 100);
    }
}

echo new Money(1999), "\n";
echo "Total: " . new Money(250), "\n";
```

```output
$19.99
Total: $2.50
```

```quiz
? Which operator calls a method on an object?
- .
* ->
- ::

? `$b = $a;` where $a is an object, then `$b->x = 5;`. What is `$a->x`?
* 5, because both refer to the same object
- Unchanged
- An error

? How do you reach a static method?
- $obj->method()
* ClassName::method()
- ClassName.method()
```

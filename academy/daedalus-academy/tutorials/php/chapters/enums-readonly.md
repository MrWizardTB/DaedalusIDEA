# Enums and Readonly Properties

## Enums

An `enum` (PHP 8.1+) is a type with a fixed set of cases. Unlike string constants, the type checker knows the allowed values:

```php run
<?php
enum Status
{
    case Draft;
    case Published;
    case Archived;
}

function label(Status $s): string
{
    return match ($s) {
        Status::Draft => "work in progress",
        Status::Published => "live",
        Status::Archived => "hidden",
    };
}

$s = Status::Published;
echo label($s), "\n";
var_dump($s === Status::Published);
echo count(Status::cases()), " cases\n";
```

```output
live
bool(true)
3 cases
```

## Backed enums

A *backed* enum gives each case a string or int value, which is handy for databases and JSON. `from` turns a value back into a case, and `tryFrom` returns `null` for unknown values:

```php run
<?php
enum Suit: string
{
    case Hearts = 'H';
    case Spades = 'S';

    public function color(): string
    {
        return match ($this) {
            self::Hearts => 'red',
            self::Spades => 'black',
        };
    }
}

echo Suit::Hearts->value, " ", Suit::Hearts->name, "\n";
echo Suit::from('S')->color(), "\n";
var_dump(Suit::tryFrom('X'));
```

```output
H Hearts
black
NULL
```

## Readonly properties

A `readonly` property can be set once, inside the class, and never changed. A class with only readonly properties is an immutable value object:

```php run
<?php
final class Money
{
    public function __construct(
        public readonly int $amount,
        public readonly string $currency,
    ) {}

    public function add(Money $other): static
    {
        return new static($this->amount + $other->amount, $this->currency);
    }
}

$a = new Money(500, "EUR");
$b = $a->add(new Money(250, "EUR"));
echo $b->amount, " ", $b->currency, "\n";

try {
    $a->amount = 1;
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
```

```output
750 EUR
Error: Cannot modify readonly property Money::$amount
```

Since PHP 8.2, `readonly class Money` makes every property readonly at once.

```quiz
? What does Suit::tryFrom('X') return for an unknown value?
* null
- An exception
- The first case

? How often can a readonly property be assigned?
- Never
* Once
- Any number of times inside the class

? What does `Status::cases()` return?
- The number of cases
* An array of all the cases
- The first case
```

# Inheritance, Interfaces and Traits

## Inheritance

```php run
<?php
abstract class Animal
{
    public function __construct(protected string $name) {}

    abstract public function sound(): string;   // subclasses must provide it

    public function speak(): string
    {
        return "{$this->name} says {$this->sound()}";
    }
}

class Dog extends Animal
{
    public function sound(): string { return "woof"; }
}

class Puppy extends Dog
{
    public function sound(): string { return parent::sound() . " (squeaky)"; }
}

foreach ([new Dog("Rex"), new Puppy("Bit")] as $a) {
    echo $a->speak(), "\n";
}
```

```output
Rex says woof
Bit says woof (squeaky)
```

`abstract` classes cannot be created with `new`; `parent::` calls the parent's version. A class marked `final` cannot be extended.

## Interfaces

An interface lists methods a class promises to have. A class can implement several:

```php run
<?php
interface Shape
{
    public function area(): float;
}

interface Named
{
    public function name(): string;
}

class Circle implements Shape, Named
{
    public function __construct(private float $r) {}
    public function area(): float { return M_PI * $this->r ** 2; }
    public function name(): string { return "circle"; }
}

class Rect implements Shape, Named
{
    public function __construct(private float $w, private float $h) {}
    public function area(): float { return $this->w * $this->h; }
    public function name(): string { return "rectangle"; }
}

function report(Shape&Named $s): string     // must be both
{
    return sprintf("%s: %.2f", $s->name(), $s->area());
}

echo report(new Circle(1)), "\n", report(new Rect(2, 3)), "\n";
var_dump(new Circle(2) instanceof Shape);
```

```output
circle: 3.14
rectangle: 6.00
bool(true)
```

## Traits

A trait is a bundle of methods that classes can include, a way to reuse code without inheritance:

```php run
<?php
trait Timestamps
{
    private array $log = [];

    public function touch(string $event): static
    {
        $this->log[] = $event;
        return $this;
    }

    public function history(): string
    {
        return implode(" → ", $this->log);
    }
}

class Post
{
    use Timestamps;
}

class Comment
{
    use Timestamps;
}

echo (new Post())->touch("created")->touch("edited")->history(), "\n";
echo (new Comment())->touch("created")->history(), "\n";
```

```output
created → edited
created
```

![extends shares a parent; implements makes a promise; use copies in a trait](images/oop.svg)

```quiz
? How many classes can a PHP class extend?
* One
- Two
- Any number

? How many interfaces can a class implement?
- One
* Any number
- None, only abstract classes

? What is a trait?
- A kind of interface
* A set of methods copied into the classes that use it
- A subclass
```

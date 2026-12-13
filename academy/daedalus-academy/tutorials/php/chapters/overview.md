# PHP Overview

PHP is a language made for the web. It started in 1994 as a set of tools for a personal home page, and grew into the language behind WordPress, Wikipedia, Drupal, Laravel and a large share of all websites.

![A browser asks, the server runs PHP, and HTML comes back](images/request.svg)

When a browser asks for a page, the web server runs the PHP script, and the script's output (usually HTML) is sent back. The visitor never sees the PHP code, only what it prints.

```php run
<?php
echo "Hello, PHP!\n";
echo "Today is a good day to learn.\n";
```

```output
Hello, PHP!
Today is a good day to learn.
```

PHP code lives between `<?php` and `?>`. In a file that contains only PHP, leave out the closing `?>`: it avoids stray whitespace being sent by accident.

## Modern PHP

PHP has changed enormously. PHP 7 made it about twice as fast, and PHP 8 added a JIT compiler, named arguments, `match`, enums, readonly properties and much stronger typing. This tutorial uses PHP 8.3:

```php run
<?php
declare(strict_types=1);

function greet(string $name, string $greeting = "Hello"): string
{
    return "$greeting, $name!";
}

echo greet("Ada"), "\n";
echo greet(greeting: "Welcome", name: "Grace"), "\n";
```

```output
Hello, Ada!
Welcome, Grace!
```

`declare(strict_types=1)` makes PHP refuse to quietly convert argument types, which catches many bugs. Put it at the top of every file.

## Running PHP

- From the command line: `php script.php` (that is what **Try it** does).
- As a quick web server for development: `php -S localhost:8000` serves the current folder.
- In production, behind a web server such as Nginx or Apache with PHP-FPM.

```quiz
? Where does PHP code run?
- In the visitor's browser
* On the web server
- In the database

? Why leave out the closing ?> in a PHP-only file?
* So no stray whitespace after it is sent as output
- It is required by PHP 8
- It makes the file run faster

? What does declare(strict_types=1) do?
- Makes variables constant
* Stops PHP from silently converting argument types
- Turns on the JIT compiler
```

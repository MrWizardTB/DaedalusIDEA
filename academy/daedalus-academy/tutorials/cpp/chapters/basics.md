# Program Structure, I/O and Types

```cpp run
#include <iostream>   // std::cout
#include <string>     // std::string

int main() {
    int age = 30;
    double price = 19.99;
    bool member = true;
    char grade = 'A';
    std::string name = "Ada";

    std::cout << name << ' ' << age << ' ' << price << ' '
              << member << ' ' << grade << '\n';
    std::cout << std::boolalpha << member << '\n';
}
```

```output
Ada 30 19.99 1 A
true
```

`main` may leave out `return 0;`. `std::boolalpha` makes streams print `true`/`false` instead of `1`/`0`.

## Types

C++ has C's types (`int`, `long`, `double`, `char`) plus `bool` and the library's `std::string`. For integers of an exact size use `<cstdint>`: `std::int32_t`, `std::uint64_t`.

## Initialisation

Braces `{}` are the modern way to initialise. They refuse *narrowing* conversions that would lose data:

```cpp run
#include <iostream>

int main() {
    int a = 3.9;      // old style: silently becomes 3
    int b{42};        // brace initialisation
    // int c{3.9};    // error: narrowing conversion
    auto d = 2.5;     // auto: the type comes from the value (double)
    std::cout << a << ' ' << b << ' ' << d << '\n';
}
```

```output
3 42 2.5
```

## const and constexpr

`const` makes a variable read-only. `constexpr` goes further: the value is computed while compiling.

```cpp run
#include <iostream>

constexpr int square(int n) { return n * n; }

int main() {
    const double pi = 3.14159;
    constexpr int area = square(12);   // computed by the compiler
    std::cout << pi << ' ' << area << '\n';
}
```

```output
3.14159 144
```

## Formatting output

`<iomanip>` controls width and precision, and C++20's `std::format` works like Python's f-strings:

```cpp run
#include <iostream>
#include <iomanip>
#include <format>

int main() {
    std::cout << std::fixed << std::setprecision(2) << 3.14159 << '\n';
    std::cout << '[' << std::setw(6) << 42 << "]\n";
    std::cout << std::format("{} has {} items costing {:.2f}\n", "cart", 3, 12.5);
}
```

```output
3.14
[    42]
cart has 3 items costing 12.50
```

## Reading input

`std::cin >> x` reads a value, and `std::getline(std::cin, line)` reads a whole line. Examples in this Academy print fixed values, because Try it runs without a keyboard.

```quiz
? What does `int b{3.9};` do?
- Stores 3
- Stores 4
* Fails to compile: brace initialisation refuses narrowing

? What type does `auto d = 2.5;` give d?
* double
- float
- int

? When is a constexpr value computed?
* At compile time
- When the program starts
- Every time it is read
```

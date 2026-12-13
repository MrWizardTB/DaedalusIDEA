# Templates

A template is a recipe for functions or classes that work with any type. The compiler writes a separate, fully typed version for each type you use, so templates cost nothing at run time.

```cpp run
#include <iostream>
#include <string>

template <typename T>
T largest(T a, T b) {
    return (a > b) ? a : b;
}

int main() {
    std::cout << largest(3, 9) << '\n';                        // T = int
    std::cout << largest(2.5, 1.5) << '\n';                    // T = double
    std::cout << largest<std::string>("pear", "apple") << '\n';
}
```

```output
9
2.5
pear
```

The compiler deduces `T` from the arguments. You can also give it explicitly, as in `largest<std::string>`.

## Class templates

`std::vector<T>` and `std::map<K, V>` are class templates. Your own look the same:

```cpp run
#include <iostream>
#include <stdexcept>
#include <vector>

template <typename T>
class Stack {
public:
    void push(T value) { items_.push_back(std::move(value)); }
    T pop() {
        if (items_.empty()) throw std::runtime_error("empty stack");
        T top = std::move(items_.back());
        items_.pop_back();
        return top;
    }
    bool empty() const { return items_.empty(); }

private:
    std::vector<T> items_;
};

int main() {
    Stack<int> s;
    s.push(1);
    s.push(2);
    std::cout << s.pop() << ' ' << s.pop() << ' ' << std::boolalpha << s.empty() << '\n';
}
```

```output
2 1 true
```

## Concepts (C++20)

Without constraints, a template accepts any type and fails with a long error deep inside when the type does not fit. A **concept** states the requirement up front:

```cpp run
#include <concepts>
#include <iostream>
#include <vector>

template <typename T>
concept Number = std::integral<T> || std::floating_point<T>;

template <Number T>
T sum(const std::vector<T>& v) {
    T total{};
    for (const T& x : v) total += x;
    return total;
}

auto twice(std::integral auto x) { return x * 2; }   // short form

int main() {
    std::cout << sum(std::vector<int>{1, 2, 3}) << ' ' << sum(std::vector<double>{0.5, 0.25}) << '\n';
    std::cout << twice(21) << '\n';
    // sum(std::vector<std::string>{"a"});   // error: std::string is not a Number
}
```

```output
6 0.75
42
```

## Templates and headers

The compiler needs a template's full definition wherever it is used, so templates are usually written entirely in header files.

## Variadic templates

`typename... Args` accepts any number of types, and a *fold expression* applies an operator across them:

```cpp run
#include <iostream>

template <typename... Args>
auto sum_all(Args... args) {
    return (args + ... + 0);
}

template <typename... Args>
void print_all(const Args&... args) {
    ((std::cout << args << ' '), ...);
    std::cout << '\n';
}

int main() {
    std::cout << sum_all(1, 2, 3, 4) << '\n';
    print_all("mixed", 42, 2.5, 'c');
}
```

```output
10
mixed 42 2.5 c 
```

```quiz
? When are template instances created?
* At compile time, one for each set of types used
- At run time, when first called
- Only once, for void*

? What does a concept do?
- Speeds up the template
* States which types a template accepts, giving clear errors
- Turns a class into an interface

? Why are templates usually defined in headers?
* The compiler needs the full definition wherever the template is used
- Headers compile faster
- The standard requires it for all functions
```

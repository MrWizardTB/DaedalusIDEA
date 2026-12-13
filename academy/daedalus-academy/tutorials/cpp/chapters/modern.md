# Modern C++ Features

A tour of features from C++17 and C++20 that make everyday code shorter and safer.

## Structured bindings

Unpack pairs, tuples, structs and map entries into named variables:

```cpp run
#include <iostream>
#include <map>
#include <string>
#include <tuple>

struct Point { int x, y; };

int main() {
    auto [x, y] = Point{3, 4};
    auto [name, age, city] = std::tuple{"Ada", 36, "London"};
    std::cout << x + y << ' ' << name << ' ' << age << ' ' << city << '\n';

    std::map<std::string, int> stock{{"tea", 4}, {"jam", 2}};
    for (const auto& [item, qty] : stock) std::cout << item << '=' << qty << ' ';
    std::cout << '\n';
}
```

```output
7 Ada 36 London
jam=2 tea=4 
```

## std::variant

A `std::variant` holds one of several types, and `std::visit` handles each case:

```cpp run
#include <iostream>
#include <string>
#include <variant>
#include <vector>

template <class... Fs> struct overloaded : Fs... { using Fs::operator()...; };

int main() {
    using Value = std::variant<int, double, std::string>;
    std::vector<Value> values{42, 2.5, std::string("maze")};
    for (const auto& v : values) {
        std::visit(overloaded{
            [](int i) { std::cout << "int " << i << '\n'; },
            [](double d) { std::cout << "double " << d << '\n'; },
            [](const std::string& s) { std::cout << "string " << s << '\n'; },
        }, v);
    }
}
```

```output
int 42
double 2.5
string maze
```

## std::span

`std::span<T>` is a non-owning view of a contiguous sequence: an array, a `std::vector` or a `std::array`. One function handles them all:

```cpp run
#include <array>
#include <iostream>
#include <span>
#include <vector>

double average(std::span<const double> values) {
    double sum = 0;
    for (double v : values) sum += v;
    return values.empty() ? 0 : sum / values.size();
}

int main() {
    std::vector<double> v{1, 2, 3};
    std::array<double, 2> a{10, 20};
    double c[] = {4, 6};
    std::cout << average(v) << ' ' << average(a) << ' ' << average(c) << '\n';
}
```

```output
2 15 5
```

## Designated initialisers and enum class

```cpp run
#include <iostream>

enum class Color { red, green, blue };   // scoped: Color::red, no implicit int

struct Config {
    int width = 800;
    int height = 600;
    bool fullscreen = false;
};

int main() {
    Config c{.width = 1920, .fullscreen = true};   // C++20
    Color col = Color::green;
    std::cout << c.width << 'x' << c.height << ' ' << std::boolalpha << c.fullscreen << ' '
              << static_cast<int>(col) << '\n';
}
```

```output
1920x600 true 1
```

Prefer `enum class` to plain `enum`: its names do not leak into the surrounding scope, and it does not convert to `int` by accident.

## Threads

The standard library has threads, mutexes and `std::jthread`, which joins automatically when it is destroyed (RAII again):

```cpp run
#include <atomic>
#include <iostream>
#include <thread>
#include <vector>

int main() {
    std::atomic<int> counter{0};
    {
        std::vector<std::jthread> workers;
        for (int i = 0; i < 4; ++i) {
            workers.emplace_back([&counter] {
                for (int j = 0; j < 1000; ++j) ++counter;
            });
        }
    }   // all jthreads join here
    std::cout << counter << '\n';
}
```

```output
4000
```

```quiz
? What does std::variant<int, std::string> hold?
- Both an int and a string
* Either an int or a string, one at a time
- A pointer to either

? Why prefer enum class to plain enum?
* Its names are scoped and it does not convert to int implicitly
- It uses less memory
- It can hold strings

? What does std::jthread do when it is destroyed?
- Detaches the thread
* Joins the thread (waits for it to finish)
- Kills the thread
```

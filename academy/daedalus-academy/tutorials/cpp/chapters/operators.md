# Operator Overloading

Your own types can define what `+`, `==`, `<<` and other operators mean. Used well, it makes code read naturally: `a + b` for vectors, `price * 3` for money.

```cpp run
#include <iostream>

struct Vec2 {
    double x, y;

    Vec2 operator+(const Vec2& o) const { return {x + o.x, y + o.y}; }
    Vec2 operator*(double k) const { return {x * k, y * k}; }
    Vec2& operator+=(const Vec2& o) {
        x += o.x;
        y += o.y;
        return *this;
    }
};

std::ostream& operator<<(std::ostream& out, const Vec2& v) {
    return out << '(' << v.x << ", " << v.y << ')';
}

int main() {
    Vec2 a{1, 2}, b{3, 4};
    std::cout << a + b << ' ' << a * 2 << '\n';
    a += b;
    std::cout << a << '\n';
}
```

```output
(4, 6) (2, 4)
(4, 6)
```

`operator<<` is a free function (not a member) because its left side is the stream, not your type.

## Comparisons: the spaceship operator

C++20's `<=>` ("spaceship") can generate all six comparisons at once. `= default` compares members in order:

```cpp run
#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

struct Version {
    int major, minor, patch;
    auto operator<=>(const Version&) const = default;
};

int main() {
    Version a{1, 4, 2}, b{1, 10, 0};
    std::cout << std::boolalpha << (a < b) << ' ' << (a == b) << '\n';

    std::vector<Version> vs{{2, 0, 0}, {1, 4, 2}, {1, 10, 0}};
    std::sort(vs.begin(), vs.end());
    for (const auto& v : vs) std::cout << v.major << '.' << v.minor << '.' << v.patch << ' ';
    std::cout << '\n';
}
```

```output
true false
1.4.2 1.10.0 2.0.0 
```

## The call operator

An object with `operator()` can be called like a function. Such *function objects* can carry state, as lambdas do:

```cpp run
#include <iostream>

class Accumulator {
public:
    int operator()(int x) { return total_ += x; }

private:
    int total_ = 0;
};

int main() {
    Accumulator acc;
    acc(5);
    acc(10);
    std::cout << acc(1) << '\n';
}
```

```output
16
```

## Guidelines

- Overload only when the meaning is obvious. `+` on a `Matrix` is clear; `+` on a `Customer` is not.
- Keep the usual meaning: `==` should not change anything, `+` should not modify its operands.
- If you define `+`, define `+=` too, and implement `+` with it.

```quiz
? Why is operator<< usually a free function?
* Its left operand is the stream, not your type
- Member operators cannot return references
- Free functions are faster

? What does `auto operator<=>(const T&) const = default;` give you?
- Only ==
* All the comparison operators, comparing members in order
- A sort function

? What makes an object callable like a function?
- operator[]
* operator()
- operator->
```

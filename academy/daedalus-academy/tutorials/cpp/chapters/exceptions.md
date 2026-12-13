# Exceptions and std::optional

## Exceptions

`throw` signals an error. The stack unwinds, running destructors, until a matching `catch` handles it:

```cpp run
#include <cmath>
#include <iostream>
#include <stdexcept>
#include <string>

double safe_sqrt(double x) {
    if (x < 0) throw std::invalid_argument("negative input: " + std::to_string(x));
    return std::sqrt(x);
}

int main() {
    try {
        std::cout << safe_sqrt(9) << '\n';
        std::cout << safe_sqrt(-1) << '\n';
        std::cout << "never printed\n";
    } catch (const std::invalid_argument& e) {
        std::cout << "invalid: " << e.what() << '\n';
    } catch (const std::exception& e) {
        std::cout << "other error: " << e.what() << '\n';
    }
}
```

```output
3
invalid: negative input: -1.000000
```

Catch by `const&`. Put specific exception types before general ones: the first matching `catch` wins.

## Standard exceptions

| Type | Meaning |
|---|---|
| `std::invalid_argument` | a bad argument |
| `std::out_of_range` | an index or key outside the valid range |
| `std::runtime_error` | an error only detectable at run time |
| `std::bad_alloc` | out of memory |

All derive from `std::exception`, which has `what()`.

## Exceptions and RAII

Because destructors run during unwinding, RAII objects clean up even when an exception passes through:

```cpp run
#include <iostream>
#include <stdexcept>

struct Guard {
    ~Guard() { std::cout << "guard released\n"; }
};

void risky() {
    Guard g;
    throw std::runtime_error("boom");
}

int main() {
    try {
        risky();
    } catch (const std::exception& e) {
        std::cout << "caught " << e.what() << '\n';
    }
}
```

```output
guard released
caught boom
```

## noexcept

`noexcept` promises a function never throws. Destructors and move operations should be `noexcept`. If a `noexcept` function does throw, the program stops.

## std::optional

Not every failure is exceptional. "Not found" is a normal answer, and `std::optional<T>` expresses it: either a value or nothing.

```cpp run
#include <iostream>
#include <map>
#include <optional>
#include <string>

std::optional<int> find_age(const std::map<std::string, int>& people, const std::string& name) {
    if (auto it = people.find(name); it != people.end()) return it->second;
    return std::nullopt;
}

int main() {
    std::map<std::string, int> people{{"Ada", 36}};
    if (auto age = find_age(people, "Ada")) {
        std::cout << "Ada is " << *age << '\n';
    }
    std::cout << find_age(people, "Bob").value_or(-1) << '\n';
}
```

```output
Ada is 36
-1
```

C++23 adds `std::expected<T, E>`, which holds either a value or an error description.

```quiz
? How should you catch exceptions?
* By const reference
- By value
- By pointer

? What runs while an exception unwinds the stack?
* The destructors of the local objects being left
- Nothing
- Only the catch block

? What does `opt.value_or(-1)` return when opt is empty?
- An exception
* -1
- 0
```

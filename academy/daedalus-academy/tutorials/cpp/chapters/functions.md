# Functions and Overloading

```cpp run
#include <iostream>
#include <string>

double average(double a, double b) {
    return (a + b) / 2;
}

void greet(const std::string& name, const std::string& greeting = "Hello") {
    std::cout << greeting << ", " << name << "!\n";
}

int main() {
    std::cout << average(3, 4) << '\n';
    greet("Ada");
    greet("Alan", "Good morning");
}
```

```output
3.5
Hello, Ada!
Good morning, Alan!
```

`greeting` has a **default argument**, used when the caller leaves it out. Default arguments must come last.

## Overloading

Several functions can share a name if their parameter types differ. The compiler picks the best match:

```cpp run
#include <iostream>
#include <string>

int twice(int x) { return x * 2; }
double twice(double x) { return x * 2; }
std::string twice(const std::string& s) { return s + s; }

int main() {
    std::cout << twice(21) << ' ' << twice(1.25) << ' ' << twice(std::string("ha")) << '\n';
}
```

```output
42 2.5 haha
```

## Passing arguments

| Parameter | Copies? | Can change the caller's value? | Use for |
|---|---|---|---|
| `T x` | yes | no | small types: `int`, `double` |
| `const T& x` | no | no | big types you only read: `std::string`, `std::vector` |
| `T& x` | no | yes | "out" parameters you change |

```cpp run
#include <iostream>
#include <vector>

void add_bonus(std::vector<int>& scores, int bonus) {   // changes the caller's vector
    for (auto& s : scores) s += bonus;
}

int total(const std::vector<int>& scores) {             // reads it without copying
    int sum = 0;
    for (int s : scores) sum += s;
    return sum;
}

int main() {
    std::vector<int> v{10, 20, 30};
    add_bonus(v, 5);
    std::cout << total(v) << '\n';
}
```

```output
75
```

## Returning several values

Return a struct, or a `std::pair`/`std::tuple` and unpack it with *structured bindings*:

```cpp run
#include <iostream>
#include <vector>
#include <utility>

std::pair<int, int> min_max(const std::vector<int>& v) {
    int lo = v[0], hi = v[0];
    for (int x : v) {
        if (x < lo) lo = x;
        if (x > hi) hi = x;
    }
    return {lo, hi};
}

int main() {
    auto [lo, hi] = min_max({8, 3, 12, 5});
    std::cout << lo << ' ' << hi << '\n';
}
```

```output
3 12
```

## inline and headers

In larger programs, declarations go in header files (`.h` / `.hpp`) and definitions in `.cpp` files. Small functions defined in headers are marked `inline` so that several files can include them.

```quiz
? Which parameter type avoids a copy and forbids changes?
- std::string s
* const std::string& s
- std::string& s

? Where must default arguments go?
* At the end of the parameter list
- At the start
- Anywhere

? What does `auto [lo, hi] = min_max(v);` do?
- Calls min_max twice
* Unpacks the returned pair into two variables
- Creates an array of two elements
```

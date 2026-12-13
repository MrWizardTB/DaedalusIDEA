# std::vector and std::array

`std::vector<T>` is a dynamic array: elements sit next to each other in memory like a C array, but the vector grows on demand and frees its memory itself. It is the container to reach for first.

```cpp run
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v{5, 3, 8};
    v.push_back(1);
    v.insert(v.begin(), 9);         // at the front
    std::cout << v.size() << " items, front " << v.front() << ", back " << v.back() << '\n';
    v.pop_back();
    v.erase(v.begin() + 1);         // remove the second element
    for (int x : v) std::cout << x << ' ';
    std::cout << '\n';
}
```

```output
5 items, front 9, back 1
9 3 8 
```

## Size and capacity

A vector reserves more room than it uses. When the room runs out it allocates a bigger block (often twice the size) and moves the elements:

![size is what you use, capacity is what is reserved](images/vector.svg)

```cpp run
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v;
    v.reserve(4);                  // ask for room up front
    for (int i = 0; i < 6; ++i) {
        v.push_back(i);
        std::cout << "size " << v.size() << " capacity " << v.capacity() << '\n';
    }
}
```

```output
size 1 capacity 4
size 2 capacity 4
size 3 capacity 4
size 4 capacity 4
size 5 capacity 8
size 6 capacity 8
```

Moving elements makes old pointers and references into the vector invalid. Do not keep `&v[0]` across a `push_back`.

## Safe and fast access

`v[i]` does no bounds check; `v.at(i)` checks and throws `std::out_of_range`:

```cpp run
#include <iostream>
#include <vector>
#include <stdexcept>

int main() {
    std::vector<int> v{1, 2, 3};
    try {
        std::cout << v.at(10) << '\n';
    } catch (const std::out_of_range& e) {
        std::cout << "out of range\n";
    }
}
```

```output
out of range
```

## 2D vectors

```cpp run
#include <iostream>
#include <vector>

int main() {
    std::vector<std::vector<int>> grid(3, std::vector<int>(4, 0));   // 3 rows, 4 columns
    grid[1][2] = 7;
    for (const auto& row : grid) {
        for (int x : row) std::cout << x;
        std::cout << '\n';
    }
}
```

```output
0000
0070
0000
```

## std::array

`std::array<T, N>` has a fixed size known at compile time. It lives where it is declared (often on the stack), and unlike a C array it knows its size and copies like a value:

```cpp run
#include <iostream>
#include <array>

int main() {
    std::array<double, 3> prices{2.5, 3.0, 4.25};
    double sum = 0;
    for (double p : prices) sum += p;
    std::cout << prices.size() << " prices, total " << sum << '\n';
}
```

```output
3 prices, total 9.75
```

```quiz
? What does v.at(10) do on a 3-element vector?
- Returns 0
* Throws std::out_of_range
- Reads memory past the end

? What can happen to pointers into a vector after push_back?
* They can become invalid if the vector reallocates
- Nothing
- They point to the new element

? When should you use std::array instead of std::vector?
- When the size changes often
* When the size is fixed and known at compile time
- Never
```

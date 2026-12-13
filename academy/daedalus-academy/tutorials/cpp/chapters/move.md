# Copy and Move

Copying a `std::vector` of a million elements copies a million elements. Often the source is about to disappear anyway, and it would be enough to hand over its memory. That is a **move**.

```cpp run
#include <iostream>
#include <string>
#include <utility>
#include <vector>

int main() {
    std::vector<std::string> a{"lots", "of", "data"};
    std::vector<std::string> b = a;              // copy: both have the data
    std::vector<std::string> c = std::move(a);   // move: c takes a's buffer

    std::cout << b.size() << ' ' << c.size() << ' ' << a.size() << '\n';
}
```

```output
3 3 0
```

![A copy duplicates the buffer; a move hands it over](images/move.svg)

`std::move` does not move anything by itself. It marks `a` as "may be taken from", and the vector's *move constructor* then steals the buffer. A moved-from object is valid but unspecified; for standard containers it is empty. Do not use it again except to assign a new value.

## When moves happen for free

Returning a local object from a function moves it (or skips the copy entirely), so returning big objects by value is cheap:

```cpp run
#include <iostream>
#include <vector>

std::vector<int> make_squares(int n) {
    std::vector<int> v;
    for (int i = 1; i <= n; ++i) v.push_back(i * i);
    return v;   // no copy
}

int main() {
    auto s = make_squares(5);
    std::cout << s.back() << '\n';
}
```

```output
25
```

## Writing your own

Most classes need **none** of the special functions: if every member is a well-behaved type (`std::string`, `std::vector`, `std::unique_ptr`), the compiler-generated copy and move do the right thing. This is the **rule of zero**.

When a class does manage a resource directly, it must define all five (the **rule of five**): destructor, copy constructor, copy assignment, move constructor and move assignment.

```cpp run
#include <iostream>
#include <utility>

class Buffer {
public:
    explicit Buffer(int n) : size_(n), data_(new int[n]{}) { std::cout << "allocate " << n << '\n'; }
    ~Buffer() { delete[] data_; }

    Buffer(const Buffer& o) : size_(o.size_), data_(new int[o.size_]) {
        std::copy(o.data_, o.data_ + size_, data_);
        std::cout << "copy\n";
    }
    Buffer(Buffer&& o) noexcept : size_(std::exchange(o.size_, 0)), data_(std::exchange(o.data_, nullptr)) {
        std::cout << "move\n";
    }
    Buffer& operator=(Buffer o) noexcept {   // copy-and-swap handles both assignments
        std::swap(size_, o.size_);
        std::swap(data_, o.data_);
        return *this;
    }
    int size() const { return size_; }

private:
    int size_;
    int* data_;
};

int main() {
    Buffer a{4};
    Buffer b = a;              // copy
    Buffer c = std::move(a);   // move
    std::cout << a.size() << ' ' << b.size() << ' ' << c.size() << '\n';
}
```

```output
allocate 4
copy
move
0 4 4
```

Mark move operations `noexcept`: containers like `std::vector` only move elements when they grow if the move cannot throw.

```quiz
? What does std::move(x) actually do?
- Copies x somewhere else
* Casts x so that a move constructor or move assignment can take its contents
- Deletes x

? What is the rule of zero?
* Prefer members that manage themselves, so you write no special member functions
- Never use zero as a value
- Classes should have zero members

? What state is a moved-from std::vector in?
- Undefined behaviour to touch
* Valid but unspecified (in practice empty); assign to it before reusing it
- Unchanged
```

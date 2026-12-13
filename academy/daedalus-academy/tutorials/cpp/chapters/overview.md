# C++ Overview

C++ was created by Bjarne Stroustrup in the 1980s as "C with classes". It keeps C's speed and direct access to memory, and adds tools for building large programs: classes, templates, a rich standard library and automatic resource management.

C++ runs game engines (Unreal), browsers (Chrome, Firefox), databases, trading systems, compilers and much of the software where speed matters most.

## Zero-cost abstractions

The core idea of C++ is that high-level features should cost nothing at run time compared with writing the low-level code by hand. A `std::vector` is as fast as a hand-managed array, and a template is as fast as a function written for one type.

```cpp run
#include <iostream>

int main() {
    std::cout << "Hello, C++!\n";
    return 0;
}
```

```output
Hello, C++!
```

`std::cout` is the standard output stream and `<<` sends values into it. `std::` is the namespace of the standard library.

## Modern C++

C++ has changed a lot. **C++11** brought `auto`, lambdas, smart pointers and move semantics; C++14, 17 and 20 added much more. This tutorial teaches modern C++20, which is safer and shorter than the C-style C++ in older books:

```cpp run
#include <iostream>
#include <vector>
#include <string>

int main() {
    std::vector<std::string> langs{"C", "C++", "Rust"};
    langs.push_back("Zig");
    for (const auto& lang : langs) {
        std::cout << lang << " has " << lang.size() << " letters\n";
    }
}
```

```output
C has 1 letters
C++ has 3 letters
Rust has 4 letters
Zig has 3 letters
```

No `new`, no `delete`, no manual array sizes: the vector manages its memory itself.

## C++ and C

Most C code is also valid C++, so the C tutorial's ideas (pointers, the stack and the heap) still apply. Good C++ code, though, rarely uses raw pointers, `malloc` or C strings. It uses the standard library's types instead.

```quiz
? What does "zero-cost abstraction" mean?
* High-level features compile to code as fast as hand-written low-level code
- Abstractions are free to download
- Classes use no memory

? Which namespace holds the standard library?
- stl
* std
- cpp

? Which C++ version introduced auto, lambdas and smart pointers?
- C++98
* C++11
- C++20
```

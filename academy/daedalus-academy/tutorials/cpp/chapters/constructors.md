# Constructors, Destructors and RAII

A **constructor** runs when an object is created; a **destructor** (`~Name`) runs when it is destroyed. Together they make C++'s most important idea possible: RAII.

```cpp run
#include <iostream>
#include <string>

class Noisy {
public:
    explicit Noisy(std::string name) : name_(std::move(name)) {
        std::cout << "construct " << name_ << '\n';
    }
    ~Noisy() { std::cout << "destroy " << name_ << '\n'; }

private:
    std::string name_;
};

int main() {
    Noisy a{"a"};
    {
        Noisy b{"b"};
        std::cout << "inner block ends\n";
    }   // b is destroyed here
    std::cout << "main ends\n";
}       // a is destroyed here
```

```output
construct a
construct b
inner block ends
destroy b
main ends
destroy a
```

Objects are destroyed automatically when they go out of scope, in reverse order of creation.

## Member initialiser lists

Initialise members after a `:`, before the body runs. It is required for `const` members and references, and avoids constructing a member twice:

```cpp run
#include <iostream>

class Rect {
public:
    Rect(double w, double h) : w_(w), h_(h) {}
    Rect() : Rect(1, 1) {}               // delegating constructor
    double area() const { return w_ * h_; }

private:
    double w_, h_;
};

int main() {
    Rect r{3, 4};
    Rect unit;
    std::cout << r.area() << ' ' << unit.area() << '\n';
}
```

```output
12 1
```

`explicit` on a one-argument constructor stops surprise conversions such as passing `42` where a `Rect` is expected.

## RAII

**Resource Acquisition Is Initialisation**: tie every resource (memory, a file, a lock, a socket) to an object. The constructor acquires it and the destructor releases it. Because destructors always run, even when a function returns early or an exception is thrown, the resource can never leak.

![The resource lives exactly as long as its owning object](images/raii.svg)

```cpp run
#include <iostream>
#include <fstream>
#include <string>

int main() {
    {
        std::ofstream out("notes.txt");    // opens the file
        out << "first line\nsecond line\n";
    }                                       // closed here, automatically

    std::ifstream in("notes.txt");
    int n = 0;
    for (std::string line; std::getline(in, line);) {
        std::cout << ++n << ": " << line << '\n';
    }
}
```

```output
1: first line
2: second line
```

`std::vector`, `std::string`, `std::fstream`, `std::unique_ptr` and `std::lock_guard` are all RAII types. That is why modern C++ rarely needs `delete` or `close`.

## A small RAII class

```cpp run
#include <iostream>
#include <chrono>

class ScopeTimer {
public:
    explicit ScopeTimer(const char* label) : label_(label), start_(std::chrono::steady_clock::now()) {}
    ~ScopeTimer() {
        auto ms = std::chrono::duration_cast<std::chrono::milliseconds>(
            std::chrono::steady_clock::now() - start_).count();
        std::cout << label_ << " finished (" << (ms < 1000 ? "under a second" : "slow") << ")\n";
    }

private:
    const char* label_;
    std::chrono::steady_clock::time_point start_;
};

int main() {
    ScopeTimer t{"work"};
    long sum = 0;
    for (int i = 0; i < 1000; ++i) sum += i;
    std::cout << "sum " << sum << '\n';
}
```

```output
sum 499500
work finished (under a second)
```

```quiz
? When does a local object's destructor run?
* When the object goes out of scope
- When the program ends
- Only if you call delete

? What does RAII tie a resource's lifetime to?
- A global variable
* An object: acquired in the constructor, released in the destructor
- The garbage collector

? Why use a member initialiser list?
* Members are initialised directly; it is required for const and reference members
- It makes the class public
- It is the only place you can call functions
```

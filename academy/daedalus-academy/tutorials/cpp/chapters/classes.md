# Classes

A class bundles data (**member variables**) with the functions that work on it (**member functions**). By default everything in a `class` is private; `public:` opens up what other code may use.

```cpp run
#include <iostream>
#include <string>

class Counter {
public:
    void increment() { ++count_; }
    void reset() { count_ = 0; }
    int value() const { return count_; }   // const: does not change the object

private:
    int count_ = 0;                        // default member initialiser
};

int main() {
    Counter clicks;
    clicks.increment();
    clicks.increment();
    std::cout << clicks.value() << '\n';
    clicks.reset();
    std::cout << clicks.value() << '\n';
}
```

```output
2
0
```

![Private data behind a public interface](images/class.svg)

## const member functions

A member function marked `const` promises not to change the object. Only `const` functions can be called on a `const` object or through a `const&`, so mark every function that only reads.

## struct vs class

`struct` and `class` are the same except for the default: `struct` members are public. By convention, `struct` is used for plain data and `class` for types that protect their rules:

```cpp run
#include <iostream>

struct Point {
    double x = 0;
    double y = 0;
};

int main() {
    Point p{3, 4};
    p.x += 1;
    std::cout << p.x << ", " << p.y << '\n';
}
```

```output
4, 4
```

## Member functions defined outside

Big classes declare members in a header and define them in a `.cpp` file with `ClassName::`:

```cpp run
#include <iostream>
#include <string>

class Account {
public:
    explicit Account(std::string owner);
    void deposit(double amount);
    double balance() const;

private:
    std::string owner_;
    double balance_ = 0;
};

Account::Account(std::string owner) : owner_(std::move(owner)) {}

void Account::deposit(double amount) {
    if (amount > 0) balance_ += amount;
}

double Account::balance() const { return balance_; }

int main() {
    Account a{"Ada"};
    a.deposit(50);
    a.deposit(-10);   // ignored
    std::cout << a.balance() << '\n';
}
```

```output
50
```

## static members

A `static` member belongs to the class, not to each object:

```cpp run
#include <iostream>

class Ticket {
public:
    Ticket() : number_(++sold) {}
    int number() const { return number_; }
    static inline int sold = 0;

private:
    int number_;
};

int main() {
    Ticket a, b, c;
    std::cout << Ticket::sold << ' ' << c.number() << '\n';
}
```

```output
3 3
```

```quiz
? What is the default access in a class?
* private
- public
- protected

? What does `int value() const` promise?
- The function returns a constant
* The function does not change the object
- The function can only be called once

? What is the only difference between struct and class?
- structs cannot have functions
* The default access: public for struct, private for class
- classes are allocated on the heap
```

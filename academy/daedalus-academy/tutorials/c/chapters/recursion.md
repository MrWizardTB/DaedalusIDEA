# Recursion

A recursive function calls itself. Every recursive function needs a **base case** that stops the recursion, and every call must move towards it.

```c run
#include <stdio.h>

long factorial(int n) {
    if (n <= 1) return 1;          /* base case */
    return n * factorial(n - 1);   /* smaller problem */
}

int main(void) {
    for (int i = 1; i <= 6; i++) {
        printf("%d! = %ld\n", i, factorial(i));
    }
    return 0;
}
```

```output
1! = 1
2! = 2
3! = 6
4! = 24
5! = 120
6! = 720
```

![factorial(4) calls go down to the base case, then results come back up](images/recursion.svg)

Each call has its own stack frame with its own `n`. The calls stack up until `n` reaches 1, and then the results are multiplied on the way back.

## Recursion on data: sum of digits

```c run
#include <stdio.h>

int digit_sum(int n) {
    if (n < 10) return n;
    return n % 10 + digit_sum(n / 10);
}

int main(void) {
    printf("%d\n", digit_sum(2026));
    return 0;
}
```

```output
10
```

## When not to recurse

Naive recursive Fibonacci recomputes the same values again and again, so `fib(40)` makes hundreds of millions of calls. A loop does the same job in 40 steps:

```c run
#include <stdio.h>

long fib(int n) {
    long a = 0, b = 1;
    for (int i = 0; i < n; i++) {
        long next = a + b;
        a = b;
        b = next;
    }
    return a;
}

int main(void) {
    printf("fib(40) = %ld\n", fib(40));
    return 0;
}
```

```output
fib(40) = 102334155
```

Very deep recursion can also overflow the stack, which crashes the program. Prefer a loop when the depth can grow with the input.

```quiz
? What happens if a recursive function has no base case?
- It returns 0
* It calls itself until the stack overflows
- The compiler adds one

? How many calls does `factorial(4)` make in total, counting the first?
- 3
* 4
- 5

? Why is the loop version of fib better than naive recursion?
* The recursive version recomputes the same values many times
- Loops cannot overflow integers
- Recursion is not allowed in C
```

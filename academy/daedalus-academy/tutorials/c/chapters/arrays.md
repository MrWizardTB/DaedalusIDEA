# Arrays

An array is a fixed number of values of one type, stored next to each other in memory. Elements are numbered from **0**.

```c run
#include <stdio.h>

int main(void) {
    int scores[5] = {90, 72, 85, 64, 99};
    printf("first: %d, last: %d\n", scores[0], scores[4]);
    scores[1] = 75;

    int sum = 0;
    for (int i = 0; i < 5; i++) {
        sum += scores[i];
    }
    printf("sum: %d\n", sum);
    return 0;
}
```

```output
first: 90, last: 99
sum: 413
```

![An int array: five 4-byte slots side by side](images/array.svg)

## Length

`sizeof` an array gives its size in bytes, so its number of elements is `sizeof arr / sizeof arr[0]`. This only works where the array is declared, not on an array passed to a function (there it has become a pointer).

```c run
#include <stdio.h>

int main(void) {
    double prices[] = {2.5, 3.0, 4.25, 1.75};   /* size from the list */
    size_t n = sizeof prices / sizeof prices[0];
    printf("%zu prices\n", n);
    return 0;
}
```

```output
4 prices
```

## No bounds checking

C does **not** check indexes. `scores[5]` on a five-element array reads or writes memory that belongs to something else. The program may crash, print garbage or appear to work, which is the worst case. Always keep indexes between `0` and `length - 1`.

## Passing arrays to functions

A function cannot learn an array's length by itself, so pass the length too:

```c run
#include <stdio.h>

int largest(const int a[], int n) {
    int best = a[0];
    for (int i = 1; i < n; i++) {
        if (a[i] > best) best = a[i];
    }
    return best;
}

int main(void) {
    int values[] = {4, 19, 7, 3};
    printf("%d\n", largest(values, 4));
    return 0;
}
```

```output
19
```

## Two dimensions

```c run
#include <stdio.h>

int main(void) {
    int grid[2][3] = {
        {1, 2, 3},
        {4, 5, 6},
    };
    for (int r = 0; r < 2; r++) {
        for (int c = 0; c < 3; c++) {
            printf("%d ", grid[r][c]);
        }
        printf("\n");
    }
    return 0;
}
```

```output
1 2 3 
4 5 6 
```

```quiz
? What is the index of the last element of `int a[10]`?
- 10
* 9
- 11

? What does C do when you read `a[10]` from `int a[10]`?
- It stops with an "index out of range" error
* Nothing checks it: the program reads memory outside the array
- It returns 0

? Why does `largest` take `n` as a parameter?
* A function cannot work out the length of an array passed to it
- Arrays are always 4 long
- n makes the function faster
```

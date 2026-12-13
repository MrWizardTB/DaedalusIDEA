# Dynamic Memory

Local variables live on the **stack** and disappear when their function returns. When you need memory whose size you only know at run time, or that must outlive the function, ask for it on the **heap**.

![Stack frames come and go; heap blocks live until you free them](images/stack-heap.svg)

| Function (`<stdlib.h>`) | Does |
|---|---|
| `malloc(bytes)` | gives a block of uninitialised memory, or `NULL` |
| `calloc(n, size)` | gives `n * size` bytes set to zero |
| `realloc(p, bytes)` | grows or shrinks a block (it may move) |
| `free(p)` | gives the block back |

```c run
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int n = 5;
    int *squares = malloc(n * sizeof *squares);
    if (squares == NULL) {
        return 1;               /* out of memory */
    }
    for (int i = 0; i < n; i++) {
        squares[i] = i * i;
    }
    for (int i = 0; i < n; i++) {
        printf("%d ", squares[i]);
    }
    printf("\n");
    free(squares);
    return 0;
}
```

```output
0 1 4 9 16 
```

`sizeof *squares` is the size of one element, so the line stays right even if you later change the type.

## Growing an array

```c run
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t cap = 2, len = 0;
    int *v = malloc(cap * sizeof *v);
    if (!v) return 1;

    for (int x = 1; x <= 9; x++) {
        if (len == cap) {
            cap *= 2;
            int *bigger = realloc(v, cap * sizeof *v);
            if (!bigger) { free(v); return 1; }
            v = bigger;
            printf("grew to %zu\n", cap);
        }
        v[len++] = x;
    }
    printf("%zu items, last %d\n", len, v[len - 1]);
    free(v);
    return 0;
}
```

```output
grew to 4
grew to 8
grew to 16
9 items, last 9
```

Store `realloc`'s result in a new variable first: if it fails it returns `NULL`, and the old block is still yours to free.

## The rules

1. Every `malloc` / `calloc` needs exactly one `free`. Forgetting it is a **memory leak**.
2. After `free(p)`, do not use `p` again (a *dangling pointer*). Setting `p = NULL` makes mistakes easier to catch.
3. Never `free` the same block twice, and never free memory you did not allocate.
4. Never return the address of a local variable: its stack frame is gone after the return.

Tools such as Valgrind and the compiler's `-fsanitize=address` option find these bugs for you.

```quiz
? What should you check after calling malloc?
* That it did not return NULL
- That the memory is zero
- That the size is a power of two

? What is a memory leak?
- Reading past the end of an array
* Allocating memory and never freeing it
- Freeing memory twice

? Why is returning `&local` from a function wrong?
- Addresses cannot be returned
* The local variable no longer exists after the function returns
- It returns a copy instead of the address
```

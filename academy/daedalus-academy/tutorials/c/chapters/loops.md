# Loops

C has three loops: `while`, `do … while` and `for`.

## while

`while` checks the condition first and repeats the body as long as it stays true:

```c run
#include <stdio.h>

int main(void) {
    int n = 1;
    while (n < 100) {
        n *= 3;
    }
    printf("%d\n", n);
    return 0;
}
```

```output
243
```

## for

`for (start; condition; step)` packs the three parts of a counting loop into one line:

```c run
#include <stdio.h>

int main(void) {
    for (int i = 1; i <= 5; i++) {
        printf("%d squared = %d\n", i, i * i);
    }
    return 0;
}
```

```output
1 squared = 1
2 squared = 4
3 squared = 9
4 squared = 16
5 squared = 25
```

![The order a for loop runs its parts in](images/for-loop.svg)

## do … while

The body runs **once before** the first check, so it always runs at least once:

```c run
#include <stdio.h>

int main(void) {
    int tries = 10;
    do {
        printf("try %d\n", tries);
        tries++;
    } while (tries < 3);
    return 0;
}
```

```output
try 10
```

## break and continue

`break` leaves the loop; `continue` skips to the next round.

```c run
#include <stdio.h>

int main(void) {
    for (int i = 1; i <= 10; i++) {
        if (i % 2 == 0) continue;   /* skip even numbers */
        if (i > 7) break;           /* stop after 7 */
        printf("%d ", i);
    }
    printf("\n");
    return 0;
}
```

```output
1 3 5 7 
```

## Nested loops

```c run
#include <stdio.h>

int main(void) {
    for (int row = 1; row <= 3; row++) {
        for (int col = 1; col <= 4; col++) {
            printf("%3d", row * col);
        }
        printf("\n");
    }
    return 0;
}
```

```output
  1  2  3  4
  2  4  6  8
  3  6  9 12
```

```quiz
? Which loop always runs its body at least once?
- while
- for
* do … while

? In `for (int i = 0; i < 3; i++)`, how many times does the body run?
- 2
* 3
- 4

? What does `continue` do?
- Leaves the loop
* Skips the rest of this round and goes to the next
- Restarts the loop from the beginning
```

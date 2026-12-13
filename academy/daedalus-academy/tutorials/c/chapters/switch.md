# switch

`switch` picks a branch by comparing an integer value with constant `case` labels. It reads more clearly than a long chain of `else if` when you test one value against many constants.

```c run
#include <stdio.h>

int main(void) {
    int day = 3;
    switch (day) {
    case 1:
        printf("Monday\n");
        break;
    case 2:
        printf("Tuesday\n");
        break;
    case 3:
        printf("Wednesday\n");
        break;
    default:
        printf("Another day\n");
    }
    return 0;
}
```

```output
Wednesday
```

## break and fall-through

`break` leaves the `switch`. Without it, execution **falls through** into the next case. That is sometimes useful, for grouping cases:

```c run
#include <stdio.h>

int main(void) {
    char c = 'e';
    switch (c) {
    case 'a':
    case 'e':
    case 'i':
    case 'o':
    case 'u':
        printf("%c is a vowel\n", c);
        break;
    default:
        printf("%c is a consonant\n", c);
    }
    return 0;
}
```

```output
e is a vowel
```

…but forgetting `break` is a classic bug:

```c run
#include <stdio.h>

int main(void) {
    int level = 1;
    switch (level) {
    case 1:
        printf("one\n");   /* no break: falls into case 2 */
    case 2:
        printf("two\n");
        break;
    case 3:
        printf("three\n");
    }
    return 0;
}
```

```output
one
two
```

## Rules

- The value must be an integer type (`int`, `char`, an `enum`). Strings and doubles do not work.
- Case labels must be constants, and each may appear only once.
- `default` runs when no case matches. It is optional, but useful for catching unexpected values.

```quiz
? What happens if a case has no `break`?
- The program does not compile
* Execution continues into the next case
- The switch starts again

? Which of these can be switched on?
* A char
- A string
- A double

? When does `default` run?
- Always, after the matching case
* When no case label matches
- Only when the value is 0
```

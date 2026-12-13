# Strings

C has no string type. A string is an array of `char` that ends with a **null character**, `'\0'`. Every string function relies on that terminator to know where the text stops.

```c run
#include <stdio.h>
#include <string.h>

int main(void) {
    char word[] = "cat";
    printf("%s has %zu letters, array size %zu\n", word, strlen(word), sizeof word);
    return 0;
}
```

```output
cat has 3 letters, array size 4
```

![The string "cat" in memory, with its terminating '\0'](images/string.svg)

`strlen` counts characters up to the terminator; the array has one more byte for `'\0'`.

## Changing characters

```c run
#include <stdio.h>
#include <ctype.h>

int main(void) {
    char name[] = "ada lovelace";
    name[0] = toupper(name[0]);
    name[4] = toupper(name[4]);
    printf("%s\n", name);
    return 0;
}
```

```output
Ada Lovelace
```

## The string functions (`<string.h>`)

| Function | Does |
|---|---|
| `strlen(s)` | length, without the `'\0'` |
| `strcmp(a, b)` | 0 if equal, <0 or >0 for order |
| `strcpy(dst, src)` | copies `src` into `dst` |
| `strcat(dst, src)` | appends `src` to `dst` |
| `strchr(s, c)` | finds a character |
| `strstr(s, sub)` | finds a substring |

`strcpy` and `strcat` do not know how big `dst` is. If the result does not fit, they write past the end of the array. Prefer `snprintf`, which never writes more than the size you give it:

```c run
#include <stdio.h>
#include <string.h>

int main(void) {
    char a[] = "apple", b[] = "apricot";
    printf("compare: %s\n", strcmp(a, b) < 0 ? "apple first" : "apricot first");

    char buf[10];
    snprintf(buf, sizeof buf, "%s+%s", a, b);
    printf("%s (%zu chars)\n", buf, strlen(buf));
    return 0;
}
```

```output
compare: apple first
apple+apr (9 chars)
```

`buf` holds only 10 bytes, so `snprintf` kept the first 9 characters and the terminator instead of overflowing the array.

## Comparing strings

`a == b` compares *addresses*, not text. Use `strcmp(a, b) == 0` to test whether two strings are equal.

```quiz
? How many bytes does `char s[] = "hi";` use?
- 2
* 3
- 4

? How do you test whether two strings have the same text?
- a == b
* strcmp(a, b) == 0
- strlen(a) == strlen(b)

? Why is snprintf safer than strcpy and strcat?
* It never writes more bytes than the size you pass
- It is faster
- It adds a second terminator
```

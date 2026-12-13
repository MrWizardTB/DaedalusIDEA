# Files

The standard library reads and writes files through `FILE *` handles from `<stdio.h>`.

| Function | Does |
|---|---|
| `fopen(path, mode)` | opens a file, or returns `NULL` |
| `fprintf(f, ...)` | like printf, into a file |
| `fgets(buf, size, f)` | reads one line (at most `size - 1` chars) |
| `fputs(s, f)` | writes a string |
| `fclose(f)` | flushes and closes |

Modes: `"r"` read, `"w"` write (empties the file first), `"a"` append, plus `"b"` for binary files.

## Writing, then reading

```c run
#include <stdio.h>

int main(void) {
    FILE *f = fopen("notes.txt", "w");
    if (f == NULL) {
        perror("notes.txt");
        return 1;
    }
    fprintf(f, "first line\n");
    fprintf(f, "%d + %d = %d\n", 2, 3, 2 + 3);
    fclose(f);

    f = fopen("notes.txt", "r");
    if (f == NULL) return 1;
    char line[100];
    int n = 0;
    while (fgets(line, sizeof line, f) != NULL) {
        printf("%d: %s", ++n, line);   /* line keeps its \n */
    }
    fclose(f);
    return 0;
}
```

```output
1: first line
2: 2 + 3 = 5
```

`perror` prints your message followed by the reason the last call failed, such as "No such file or directory".

## Appending

```c run
#include <stdio.h>

int main(void) {
    for (int run = 1; run <= 3; run++) {
        FILE *f = fopen("log.txt", "a");
        if (!f) return 1;
        fprintf(f, "run %d\n", run);
        fclose(f);
    }
    FILE *f = fopen("log.txt", "r");
    if (!f) return 1;
    int c, lines = 0;
    while ((c = fgetc(f)) != EOF) {
        if (c == '\n') lines++;
    }
    fclose(f);
    printf("log.txt has %d lines\n", lines);
    return 0;
}
```

```output
log.txt has 3 lines
```

`fgetc` returns an `int`, not a `char`, so that it can return the special value `EOF` at the end of the file.

## Always check and close

`fopen` fails for many reasons: a missing file, a wrong folder, no permission. Check for `NULL` every time. Close every file you open; data you wrote may stay in a buffer until `fclose`.

```quiz
? What does mode "w" do to an existing file?
- Adds to the end
* Empties it before writing
- Opens it read-only

? Why does fgetc return int instead of char?
* So it can return EOF, which is not a valid character
- Characters are 4 bytes in files
- For speed

? What does fopen return when it fails?
- 0 bytes
- EOF
* NULL
```

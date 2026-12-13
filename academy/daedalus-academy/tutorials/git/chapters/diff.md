# Seeing Changes with diff

`git diff` shows exactly which lines changed: `-` lines were removed, `+` lines were added.

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

printf "flour\nwater\nyeast\n" > bread.txt
git add . && git commit -q -m "Add bread"

printf "flour\nwarm water\nyeast\nsalt\n" > bread.txt
git diff
```

```output
diff --git a/bread.txt b/bread.txt
index b5ffb55..790ff25 100644
--- a/bread.txt
+++ b/bread.txt
@@ -1,3 +1,4 @@
 flour
-water
+warm water
 yeast
+salt
```

![Reading a diff: - removed, + added, the rest is context](images/diff.svg)

The `@@ -1,3 +1,4 @@` line says: in the old file, 3 lines from line 1; in the new file, 4 lines from line 1.

## Which changes?

| Command | Compares |
|---|---|
| `git diff` | working folder ↔ staging area (unstaged changes) |
| `git diff --staged` | staging area ↔ last commit (what will be committed) |
| `git diff HEAD` | working folder ↔ last commit (everything) |
| `git diff main feature` | two branches |
| `git diff HEAD~3 -- file` | a file now ↔ three commits ago |

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "one" > a.txt; git add .; git commit -q -m "Start"
echo "two" >> a.txt
git add a.txt                          # staged
echo "three" >> a.txt                  # not staged
echo "unstaged:"; git diff | tail -n 1
echo "staged:";   git diff --staged | tail -n 1
```

```output
unstaged:
+three
staged:
+two
```

## Summaries

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

printf "a\nb\nc\n" > x.txt; echo "1" > y.txt; git add .; git commit -q -m "Start"
printf "a\nB\nc\nd\n" > x.txt; echo "2" > y.txt
git diff --stat
git diff --name-only
```

```output
 x.txt | 3 ++-
 y.txt | 2 +-
 2 files changed, 3 insertions(+), 2 deletions(-)
x.txt
y.txt
```

`git diff --word-diff` highlights changed words instead of whole lines, which suits prose.

```quiz
? What does git diff show with no arguments?
* Changes in the working folder that are not staged yet
- Every change since the first commit
- Changes on the remote

? How do you see what will go into the next commit?
- git diff HEAD~1
* git diff --staged
- git status --diff

? In a diff, what does a line starting with + mean?
* A line that was added
- A line that is important
- A line that was moved
```

# Reading History

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

for step in "Add README" "Add bread recipe" "Add salt" "Fix typo in README"; do
    echo "$step" >> log.txt
    git add log.txt && git commit -q -m "$step"
done

git log --format="%s"                 # newest first
echo "---"
git log --format="%s" -2              # only the last two
echo "---"
git rev-list --count HEAD             # how many commits
```

```output
Fix typo in README
Add salt
Add bread recipe
Add README
---
Fix typo in README
Add salt
---
4
```

Plain `git log` shows each commit's full hash, author, date and message. `git log --oneline` shows one line per commit: a short hash and the subject.

## HEAD and relative names

**HEAD** means "the commit you are on now". `HEAD~1` is its parent, `HEAD~2` its grandparent:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

for n in 1 2 3; do echo "$n" > n.txt; git add n.txt; git commit -q -m "Version $n"; done
git log -1 --format=%s HEAD
git log -1 --format=%s HEAD~1
git log -1 --format=%s HEAD~2
git show HEAD~1:n.txt                 # a file as it was in that commit
```

```output
Version 3
Version 2
Version 1
2
```

## Searching history

| Command | Shows |
|---|---|
| `git log -- path` | commits that touched a file |
| `git log --author=Ada` | commits by an author |
| `git log --grep=fix -i` | commits whose message mentions "fix" |
| `git log -S "text"` | commits that added or removed "text" |
| `git log --since="2 weeks ago"` | recent commits |
| `git blame file` | who last changed each line |

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > app.txt; git add .; git commit -q -m "Add app"
echo "x" > docs.txt; git add .; git commit -q -m "Add docs"
echo "b" >> app.txt; git add .; git commit -q -m "Fix app startup"
git log --format=%s -- app.txt
echo "---"
git log --format=%s -i --grep=fix
```

```output
Fix app startup
Add app
---
Fix app startup
```

![git log lists commits from HEAD backwards](images/history.svg)

```quiz
? What is HEAD?
* The commit you currently have checked out
- The first commit in the repository
- The remote repository

? What does HEAD~2 refer to?
* The commit two steps before HEAD
- The second commit ever made
- Two commits after HEAD

? Which command lists only the commits that changed app.txt?
- git blame app.txt
* git log -- app.txt
- git show app.txt
```

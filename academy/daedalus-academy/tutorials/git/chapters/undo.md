# Undoing Things

Git makes almost everything reversible. Pick the command by **where** the change you want to undo is.

![Which undo command for which place](images/undo.svg)

## Discard changes in a file

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "good" > a.txt; git add .; git commit -q -m "Good version"
echo "oops" > a.txt
git restore a.txt                      # back to the last commit (unsaved edits are lost!)
cat a.txt
```

```output
good
```

## Unstage a file

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "1" > a.txt; git add .; git commit -q -m "Start"
echo "secret=123" > .env
git add .env
git restore --staged .env              # unstage; the file itself is kept
git status --short
```

```output
?? .env
```

## Fix the last commit

`git commit --amend` replaces the last commit: use it to fix its message or add a forgotten file.

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > app.txt; git add .; git commit -q -m "Add app wiht typo"
echo "tests" > test.txt
git add test.txt
git commit -q --amend -m "Add app and its tests"
git log --format=%s
git show --format= --name-only HEAD
```

```output
Add app and its tests
app.txt
test.txt
```

## Undo a commit that is already shared: revert

`git revert` makes a **new** commit that undoes an old one. History is kept, so it is safe on shared branches:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "v1" > app.txt; git add .; git commit -q -m "Release v1"
echo "v2 (broken)" > app.txt; git add .; git commit -q -m "Release v2"
git revert --no-edit HEAD >/dev/null
cat app.txt
git log --format=%s
```

```output
v1
Revert "Release v2"
Release v2
Release v1
```

## Move a branch back: reset

`git reset` moves the current branch to an earlier commit. Use it only on commits you have **not** pushed:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

for n in 1 2 3; do echo "$n" > n.txt; git add .; git commit -q -m "Commit $n"; done
git reset -q --soft HEAD~1             # undo the commit, keep its changes staged
git status --short
git log --format=%s
```

```output
M  n.txt
Commit 2
Commit 1
```

| Mode | Commits | Staging area | Working folder |
|---|---|---|---|
| `--soft` | moved back | kept | kept |
| `--mixed` (default) | moved back | reset | kept |
| `--hard` | moved back | reset | **reset: changes lost** |

## The safety net: reflog

`git reflog` lists every position HEAD has had, including commits you "lost" with `reset --hard`. You can get them back with `git reset --hard <hash>` for about 90 days.

```quiz
? Which command undoes a commit that others already pulled?
* git revert
- git reset --hard
- git commit --amend

? What does git restore --staged file do?
* Unstages the file and keeps your edits
- Deletes the file
- Commits the file

? What does git reset --hard HEAD~1 do to uncommitted changes?
- Keeps them
- Stages them
* Throws them away
```

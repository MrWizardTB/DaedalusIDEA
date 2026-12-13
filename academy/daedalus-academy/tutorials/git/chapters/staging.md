# Staging and Committing

## The edit, add, commit cycle

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

printf "flour\nwater\n" > bread.txt
git add bread.txt && git commit -q -m "Add bread recipe"

echo "salt" >> bread.txt             # change a tracked file
echo "eggs" > cake.txt               # a new file
git status --short
git add .                             # stage everything in this folder
git status --short
git commit -q -m "Add salt and a cake recipe"
git log --format=%s
```

```output
 M bread.txt
?? cake.txt
M  bread.txt
A  cake.txt
Add salt and a cake recipe
Add bread recipe
```

In the short status, the **first column** is the staging area and the **second** is the working folder: ` M` is modified but not staged, `M ` is staged, `A ` is a new staged file.

## Committing part of your work

Stage only the files that belong together, so each commit is one logical change:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "v1" > app.txt; echo "draft" > notes.txt
git add app.txt notes.txt && git commit -q -m "Start"

echo "v2" > app.txt                   # finished work
echo "half-written idea" > notes.txt  # unfinished
git add app.txt
git commit -q -m "Update app to v2"
git status --short
```

```output
 M notes.txt
```

`git add -p` goes further: it asks about each changed *hunk* inside a file, so you can stage part of a file.

## Writing commit messages

A good message says **what** changed and **why**, in the imperative mood, like a command:

```text
Add salt to the bread recipe

Unsalted bread tasted flat in testing; 10 g per loaf.
```

- A short first line (about 50 characters), then a blank line, then details if needed.
- `git commit` without `-m` opens your editor for a longer message.

## Removing and renaming

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "old notes" > old.txt; echo "first draft" > draft.txt
git add . && git commit -q -m "Add files"
git mv draft.txt final.txt            # rename, and stage the rename
git rm -q old.txt                     # delete, and stage the deletion
git status --short
```

```output
R  draft.txt -> final.txt
D  old.txt
```

```quiz
? What does M in the FIRST column of git status --short mean?
* The file is modified and staged
- The file is modified but not staged
- The file is merged

? Why stage files separately instead of committing everything at once?
* So each commit holds one logical change
- Git requires it
- It makes the repository smaller

? Which commit message follows the convention?
- fixed stuff
* Fix crash when the cart is empty
- I have fixed the crash that happened when ...
```

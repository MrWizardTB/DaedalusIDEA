# Merge Conflicts

When two branches change the **same lines** of a file differently, Git cannot decide which version to keep. It stops the merge and marks the conflict in the file for you to resolve.

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

printf "title: Recipes\ncolour: blue\n" > site.txt; git add .; git commit -q -m "Start"
git switch -q -c redesign
sed -i 's/blue/green/' site.txt; git commit -q -am "Make it green"
git switch -q main
sed -i 's/blue/red/' site.txt;   git commit -q -am "Make it red"

git merge redesign >/dev/null || echo "merge stopped: conflict"
git status --short
cat site.txt
```

```output
merge stopped: conflict
UU site.txt
title: Recipes
<<<<<<< HEAD
colour: red
=======
colour: green
>>>>>>> redesign
```

![Conflict markers: ours above =======, theirs below](images/conflict.svg)

- Between `<<<<<<< HEAD` and `=======` is **your** version (the current branch).
- Between `=======` and `>>>>>>> redesign` is **their** version (the branch being merged).
- `UU` in the status means "both modified, unmerged".

## Resolving

Edit the file into the version you want, remove the markers, then `git add` it and commit:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

printf "colour: blue\n" > site.txt; git add .; git commit -q -m "Start"
git switch -q -c redesign; echo "colour: green" > site.txt; git commit -q -am "Green"
git switch -q main;        echo "colour: red" > site.txt;   git commit -q -am "Red"
git merge redesign >/dev/null

echo "colour: dark red" > site.txt     # the resolution: our own choice
git add site.txt
git commit -q --no-edit
cat site.txt
git log --graph --format=%s
```

```output
colour: dark red
*   Merge branch 'redesign'
|\  
| * Green
* | Red
|/  
* Start
```

## Shortcuts

| Command | Does |
|---|---|
| `git checkout --ours file` | keep your version of the file |
| `git checkout --theirs file` | keep their version |
| `git merge --abort` | give up and return to before the merge |
| `git mergetool` | open a visual merge tool |

## Fewer conflicts

- Merge `main` into long-lived branches often, or keep branches short.
- Keep commits small and focused.
- Agree on formatting (an auto-formatter) so whitespace changes do not collide.

```quiz
? When does a merge conflict happen?
* When both branches changed the same lines differently
- Whenever two branches change the same file
- When a branch is deleted

? What is between <<<<<<< HEAD and =======?
* Your current branch's version
- The other branch's version
- The original version

? How do you cancel a merge that has conflicts?
- git reset --soft
* git merge --abort
- git conflict --undo
```

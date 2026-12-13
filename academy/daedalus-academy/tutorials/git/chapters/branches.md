# Branches

A **branch** is a movable name that points to a commit. When you commit, the current branch moves forward to the new commit. Branches let you work on a feature without disturbing `main`, and creating one is instant.

![A branch is a pointer; HEAD says which branch you are on](images/branches.svg)

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "home page" > site.txt; git add .; git commit -q -m "Add home page"

git switch -q -c feature/contact        # create a branch and switch to it
echo "contact page" >> site.txt; git commit -q -am "Add contact page"

git branch                              # * marks the current branch
echo "--- main:";    git log --format=%s main
echo "--- feature:"; git log --format=%s feature/contact
```

```output
* feature/contact
  main
--- main:
Add home page
--- feature:
Add contact page
Add home page
```

`git commit -am` stages every change to tracked files and commits in one step.

## Switching

Switching branches changes the files in your folder to match that branch:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "v1" > app.txt; git add .; git commit -q -m "v1"
git switch -q -c experiment
echo "v2 experiment" > app.txt; git commit -q -am "Try v2"

git switch -q main;       echo "on main: $(cat app.txt)"
git switch -q experiment; echo "on experiment: $(cat app.txt)"
```

```output
on main: v1
on experiment: v2 experiment
```

Commit or stash your changes before switching; Git refuses to switch if it would overwrite uncommitted work.

## Managing branches

| Command | Does |
|---|---|
| `git branch` | list local branches |
| `git switch name` | switch to a branch |
| `git switch -c name` | create a branch and switch to it |
| `git branch -d name` | delete a branch that has been merged |
| `git branch -D name` | delete it even if not merged |
| `git branch -m new` | rename the current branch |

Older guides use `git checkout name` and `git checkout -b name`; they still work.

## Naming

Short names that say what the work is: `feature/search`, `fix/login-timeout`, `docs/install`. The slash is only a convention.

```quiz
? What is a Git branch?
* A movable name that points to a commit
- A full copy of the project folder
- A remote server

? Which command creates a branch and switches to it?
- git branch -s name
* git switch -c name
- git new name

? What happens to your files when you switch branches?
* They change to match the branch you switch to
- Nothing; only the name changes
- They are deleted
```

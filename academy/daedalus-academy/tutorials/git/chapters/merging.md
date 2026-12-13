# Merging

`git merge other` brings the commits of another branch into the current one.

## Fast-forward

If `main` has no new commits since the branch started, Git simply moves `main` forward. No new commit is needed:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > a.txt; git add .; git commit -q -m "Start"
git switch -q -c feature
echo "b" > b.txt; git add .; git commit -q -m "Add b"
git switch -q main
git merge --ff-only -q feature
git log --format=%s
```

```output
Add b
Start
```

## Merge commit

If both branches have new commits, Git creates a **merge commit** with two parents, joining the two lines of history:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > a.txt; git add .; git commit -q -m "Start"
git switch -q -c feature
echo "b" > b.txt; git add .; git commit -q -m "Add b on feature"
git switch -q main
echo "c" > c.txt; git add .; git commit -q -m "Add c on main"

git merge -q --no-edit feature
ls
git log --graph --format=%s
```

```output
a.txt
b.txt
c.txt
*   Merge branch 'feature'
|\  
| * Add b on feature
* | Add c on main
|/  
* Start
```

![Fast-forward versus a merge commit](images/merge.svg)

## After merging

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > a.txt; git add .; git commit -q -m "Start"
git switch -q -c done-feature
echo "b" > b.txt; git add .; git commit -q -m "Finish feature"
git switch -q main && git merge -q done-feature
git branch --merged                    # branches already merged into main
git branch -d done-feature >/dev/null && echo "after deleting:" && git branch
```

```output
  done-feature
* main
after deleting:
* main
```

## Merge or squash?

- `git merge feature` keeps every commit of the branch.
- `git merge --squash feature` combines the branch into one change that you then commit: tidy, but the individual commits are lost.
- On GitHub and GitLab the pull request page offers both, plus rebase.

```quiz
? When can Git fast-forward?
* When the current branch has no new commits since the other branch started
- Always
- Only when the branches touch different files

? How many parents does a merge commit have?
- One
* Two
- None

? Which branches does git branch --merged list?
* Branches whose commits are already in the current branch
- Branches that were deleted
- Remote branches only
```

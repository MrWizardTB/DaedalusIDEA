# Rebase and Stash

## Rebase

`git rebase main` (run on a feature branch) replays the branch's commits **on top of** the latest `main`. The result is a straight line of history instead of a merge commit:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "a" > a.txt; git add .; git commit -q -m "Start"
git switch -q -c feature
echo "f" > f.txt; git add .; git commit -q -m "Feature work"
git switch -q main
echo "m" > m.txt; git add .; git commit -q -m "Main moved on"

git switch -q feature
git rebase -q main
git log --graph --format=%s
```

```output
* Feature work
* Main moved on
* Start
```

![Rebase moves the branch's commits onto the new tip of main](images/rebase.svg)

Rebased commits are **new commits** (new hashes). So:

> Never rebase commits that other people already have. Rebase your own local work; merge shared branches.

## Interactive rebase

`git rebase -i HEAD~3` opens a list of the last three commits in your editor. Change `pick` to `reword` (edit the message), `squash` (join with the previous commit), `drop` (remove) or reorder the lines. It is the standard way to tidy a branch before a pull request.

## Stash

`git stash` puts your uncommitted changes aside and gives you a clean folder, for example to switch branches quickly. `git stash pop` brings them back:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "stable" > app.txt; git add .; git commit -q -m "Stable"
echo "half-done change" > app.txt

git stash push -q -m "wip: new header"
echo "after stash: $(cat app.txt)"
git stash list | sed 's/^stash@{0}: On main: /stash 0: /'

git stash pop -q
echo "after pop: $(cat app.txt)"
```

```output
after stash: stable
stash 0: wip: new header
after pop: half-done change
```

| Command | Does |
|---|---|
| `git stash` | save changes and clean the folder |
| `git stash -u` | also stash untracked files |
| `git stash list` | list stashes |
| `git stash pop` | re-apply the latest stash and drop it |
| `git stash apply` | re-apply but keep it in the list |

## cherry-pick

`git cherry-pick <commit>` copies one commit from another branch onto the current one, for example a bug fix that also belongs on a release branch.

```quiz
? What does git rebase main do on a feature branch?
* Replays the branch's commits on top of main
- Deletes main
- Creates a merge commit

? Which commits should you not rebase?
* Commits that other people already have
- Commits on your own local branch
- The most recent commit

? What does git stash pop do?
* Re-applies the latest stashed changes and removes them from the stash list
- Deletes all stashes
- Commits the stash
```

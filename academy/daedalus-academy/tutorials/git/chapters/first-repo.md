# Your First Repository

## One-time setup

Tell Git who you are; the name and email go into every commit you make:

```bash
git config --global user.name "Ada Lovelace"
git config --global user.email "ada@example.com"
git config --global init.defaultBranch main
```

## Create a repository

`git init` turns the current folder into a repository:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "# Recipes" > README.md
git status --short
git add README.md
git commit -q -m "Add README"
git log --format="%s by %an"
```

```output
?? README.md
Add README by Ada
```

`git status --short` shows `??` for an *untracked* file: one Git is not yet tracking.

## The three places

![Working folder → staging area → repository](images/three-areas.svg)

1. **Working folder**: the files you edit.
2. **Staging area** (the *index*): what will go into the next commit. `git add` puts changes here.
3. **Repository**: the commits. `git commit` saves the staging area as a new commit.

The staging area lets you commit only part of your work, for example one finished change while another is still in progress.

## Status

`git status` is the command you will run most. It tells you which branch you are on and what is changed, staged and untracked:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "flour" > bread.txt
echo "eggs" > cake.txt
git add bread.txt
git status --short
```

```output
A  bread.txt
?? cake.txt
```

`A ` means added to the staging area; `??` means untracked.

```quiz
? What does git init do?
* Turns the current folder into a Git repository
- Downloads a repository
- Creates a commit

? What does git add do?
- Saves a commit
* Puts changes into the staging area for the next commit
- Uploads files to GitHub

? What does ?? mean in git status --short?
* The file is untracked
- The file has a conflict
- The file was deleted
```

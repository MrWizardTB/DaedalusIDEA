# Remotes: clone, push, pull

A **remote** is another copy of the repository, usually on GitHub or a company server. Here a folder on the same disk plays the role of the server, so the examples run offline; with a real server only the URL changes.

![push sends your commits; fetch and pull bring theirs](images/remote.svg)

## Clone and push

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null
git init -q --bare -b main server.git          # plays GitHub

git clone -q server.git ada 2>/dev/null && cd ada
git config user.name "Ada" && git config user.email "ada@example.com"
echo "# Recipes" > README.md; git add .; git commit -q -m "Add README"
git push -q origin main
git remote -v | head -1 | sed 's|\t.*/|\t…/|'
git log --format=%s origin/main
```

```output
origin	…/server.git (fetch)
Add README
```

- `git clone URL` downloads the whole history and sets up a remote called **origin**.
- `git push origin main` sends your new commits to the remote's `main`.
- `origin/main` is your local record of where the remote's `main` was when you last talked to it.

## Pull someone else's work

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null
git init -q --bare -b main server.git
for who in ada alan; do
    git clone -q server.git "$who" 2>/dev/null
    git -C "$who" config user.name "$who"; git -C "$who" config user.email "$who@example.com"
done

cd ada;  echo "v1" > app.txt; git add .; git commit -q -m "Ada: v1"; git push -q origin main; cd ..
cd alan; git pull -q origin main
echo "alan has: $(cat app.txt)"
echo "v2" > app.txt; git commit -q -am "Alan: v2"; git push -q origin main; cd ..

cd ada
git fetch -q                                   # download, but do not change my branch
git status --short --branch | head -1
git pull -q --ff-only
git log --format="%s (%an)"
```

```output
alan has: v1
## main...origin/main [behind 1]
Alan: v2 (alan)
Ada: v1 (ada)
```

- `git fetch` downloads new commits and updates `origin/main`, without touching your files.
- `git pull` is `fetch` followed by merging (or rebasing) `origin/main` into your branch.
- `git push` is refused if the remote has commits you do not have yet: pull first, then push.

## Pushing a new branch

```bash
git switch -c feature/search
git push -u origin feature/search     # -u: remember the upstream, so later just "git push"
```

```quiz
? What does git clone set up automatically?
* A remote called origin pointing at the source
- A new empty repository
- A branch called clone

? What is the difference between fetch and pull?
* fetch only downloads; pull downloads and integrates into your branch
- There is none
- pull only works for tags

? Your push is rejected because the remote has new commits. What do you do?
- Push with --force immediately
* Pull, resolve any conflicts, then push
- Delete the remote branch
```

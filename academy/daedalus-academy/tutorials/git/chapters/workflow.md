# Pull Requests and Good Habits

## The feature-branch workflow

Most teams work like this:

1. Update `main`: `git switch main && git pull`.
2. Create a branch: `git switch -c fix/cart-total`.
3. Commit in small, focused steps.
4. Push the branch: `git push -u origin fix/cart-total`.
5. Open a **pull request** (GitHub, Codeberg) or **merge request** (GitLab).
6. Teammates review; automated checks (CI) run the tests.
7. When approved and green, merge it, then delete the branch.

![The feature-branch workflow](images/workflow.svg)

A pull request is not a Git feature but a page on the hosting site: it shows the branch's diff, collects review comments, and records the decision to merge.

## A full round in one script

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null
git init -q --bare -b main server.git
git clone -q server.git me 2>/dev/null && cd me
git config user.name "Ada" && git config user.email "ada@example.com"
echo "total = sum(prices)" > cart.py; git add .; git commit -q -m "Add cart"; git push -q origin main

git switch -q -c fix/cart-total
echo "total = round(sum(prices), 2)" > cart.py
git commit -q -am "Round the cart total to cents"
git push -q -u origin fix/cart-total

# … the pull request is reviewed and merged on the server; locally that is:
git switch -q main && git merge -q --no-ff --no-edit fix/cart-total && git push -q origin main
git branch -q -d fix/cart-total && git push -q origin --delete fix/cart-total

git log --graph --format=%s origin/main
```

```output
*   Merge branch 'fix/cart-total'
|\  
| * Round the cart total to cents
|/  
* Add cart
```

## Good habits

- **Commit often, push daily.** Small commits are easy to review and to revert.
- **One change per commit**, with a message that says why.
- **Pull before you start** and keep branches short-lived.
- **Never commit secrets.** A password that reached a pushed commit must be treated as leaked and changed, even if you delete it later.
- **Never force-push shared branches.** If you must update your own pushed branch after a rebase, use `git push --force-with-lease`, which refuses if someone else pushed in the meantime.
- **Read before you merge**: `git log main..feature` lists what a branch would bring in.

## Where to go next

- `git help <command>` and the free book *Pro Git* (git-scm.com/book).
- Your IDE's Git panel shows the same operations visually: once you understand the commands, the buttons are easy.

```quiz
? What is a pull request?
* A page on the hosting site to review and merge a branch
- A Git command that downloads changes
- A request to delete a branch

? A password was committed and pushed. What should you do?
* Change the password; it must be treated as leaked
- Delete the file in a new commit; that is enough
- Nothing, the repository is private

? Why prefer --force-with-lease over --force?
* It refuses to overwrite commits someone else pushed meanwhile
- It is faster
- It also pushes tags
```

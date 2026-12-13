# What Git Is

**Git** is a version control system: it records snapshots of a project's files over time, so you can see what changed, when and why, go back to any earlier state, and work in parallel with other people without overwriting each other's work. Almost every software project uses it, and sites such as GitHub, GitLab and Codeberg host Git repositories.

![Each commit is a snapshot that points to the one before it](images/commits.svg)

## Key words

| Word | Meaning |
|---|---|
| **repository** (repo) | a project folder whose history Git tracks, stored in its hidden `.git` folder |
| **commit** | a saved snapshot of the files, with an author, a date and a message |
| **branch** | a movable name for a line of commits |
| **remote** | a copy of the repository somewhere else, such as GitHub |

## Git is distributed

Every clone holds the **whole history**. You can commit, browse history and create branches offline; you only need the network to exchange commits with a remote.

## Practising safely

Each example in this tutorial starts with the same two lines. They create a fresh repository in a temporary folder and set a name and email for the commits, so nothing touches your real projects or settings:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

ls -A
git status --short --branch
```

```output
.git
## No commits yet on main
```

Commit IDs (hashes) depend on the exact time of each commit, so the examples print commit messages instead of hashes.

```quiz
? What is a commit?
* A saved snapshot of the project with an author, date and message
- A copy of the project on a server
- A file that lists changes to make later

? Where does Git store a repository's history?
- On GitHub only
* In the hidden .git folder of the project
- In your home folder

? Why can you commit without an internet connection?
* Every clone contains the whole history
- Commits are stored in the cloud later
- You cannot
```

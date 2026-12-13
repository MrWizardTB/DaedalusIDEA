# Navigating the File System

Files live in a tree of **directories** (folders). The top of the tree is `/`. Your home directory is `~`. At every moment the shell has a **current directory**, and relative paths start from there.

![The file system is a tree; paths walk through it](images/tree.svg)

```bash run
cd "$(mktemp -d)"            # start in a fresh, empty folder
mkdir -p projects/site/css projects/notes
cd projects
pwd | sed 's|.*/projects|…/projects|'   # print the current directory (shortened)
ls
cd site
ls -F                        # -F marks directories with /
cd ..                        # up one level
cd notes && pwd | sed 's|.*/projects|…/projects|'
```

```output
…/projects
notes
site
css/
…/projects/notes
```

| Command | Does |
|---|---|
| `pwd` | print the current directory |
| `ls` | list a directory (`-l` long format, `-a` include hidden files) |
| `cd dir` | change directory |
| `cd ..` | go up one level |
| `cd` or `cd ~` | go home |
| `cd -` | go back to the previous directory |
| `mkdir -p a/b/c` | create directories, including parents |

## Absolute and relative paths

- An **absolute** path starts at `/`: `/home/ada/projects/site`.
- A **relative** path starts at the current directory: `site/css`, `../notes`.
- `.` is the current directory and `..` is its parent.

## Hidden files

Names starting with `.` are hidden from a plain `ls`. Configuration files are often hidden: `.bashrc`, `.gitignore`, `.env`.

```bash run
cd "$(mktemp -d)"
touch visible.txt .hidden
ls
echo "---"
ls -A          # all except . and ..
```

```output
visible.txt
---
.hidden
visible.txt
```

## Finding files

`find` searches a directory tree:

```bash run
cd "$(mktemp -d)"
mkdir -p src/lib docs
touch src/main.c src/lib/util.c src/lib/util.h docs/guide.md
find . -name "*.c" | sort
find . -type d | sort
```

```output
./src/lib/util.c
./src/main.c
.
./docs
./src
./src/lib
```

```quiz
? What does `cd ..` do?
- Goes to the home directory
* Goes up one directory level
- Lists the parent directory

? Which path is absolute?
* /home/ada/notes
- notes/today.txt
- ../notes

? Why doesn't `ls` show .bashrc?
* Names starting with a dot are hidden unless you use -a or -A
- .bashrc is a directory
- It is a system file that cannot be listed
```

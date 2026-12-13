# Ignoring Files and Tagging Releases

## .gitignore

Some files must never be committed: build output, dependencies, logs, secrets. List patterns in a `.gitignore` file at the root of the repository:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

cat > .gitignore <<'END'
# build output
/target/
*.log
.env
node_modules/
END
mkdir -p target node_modules/lib src
touch target/app debug.log .env node_modules/lib/x.js src/main.rs
git add .
git status --short
```

```output
A  .gitignore
A  src/main.rs
```

| Pattern | Ignores |
|---|---|
| `*.log` | every .log file anywhere |
| `/target/` | the target folder at the root only |
| `build/` | any folder named build |
| `!keep.log` | exception: do not ignore keep.log |

`git check-ignore -v file` tells you which rule ignores a file. Ignoring does not affect files that are **already tracked**: remove those from the index first with `git rm --cached file`.

## Tags

A tag is a permanent name for one commit, normally a release:

```bash run
cd "$(mktemp -d)" && export GIT_CONFIG_GLOBAL=/dev/null   # a throwaway practice folder
git init -q -b main && git config user.name "Ada" && git config user.email "ada@example.com"

echo "1.0" > VERSION; git add .; git commit -q -m "Release 1.0"
git tag -a v1.0.0 -m "First release"
echo "1.1" > VERSION; git add .; git commit -q -m "Release 1.1"
git tag -a v1.1.0 -m "Second release"
echo "wip" >> VERSION; git add .; git commit -q -m "Start 1.2"

git tag
git describe --tags | cut -d- -f1-2
git show v1.0.0:VERSION
```

```output
v1.0.0
v1.1.0
v1.1.0-1
1.0
```

`git describe` says where you are relative to the latest tag: `v1.1.0-1-g…` means one commit after v1.1.0 (the rest is the short hash). Tags are not pushed by default: `git push origin v1.1.0` or `git push --tags`.

## Semantic versioning

Release tags usually follow **SemVer**, `MAJOR.MINOR.PATCH`: increase MAJOR for incompatible changes, MINOR for new features, PATCH for bug fixes. A suffix marks a pre-release: `v2.0.0-beta.1`.

```quiz
? Which .gitignore line ignores every .log file?
* *.log
- /log
- log/*

? You added a file to .gitignore but Git still tracks it. Why?
* It was already tracked; remove it with git rm --cached
- .gitignore only works after a push
- The pattern needs quotes

? Under SemVer, a bug-fix release after 2.3.1 is…
- 3.0.0
- 2.4.0
* 2.3.2
```

# Permissions and Processes

## Reading permissions

Every file has an owner, a group, and three sets of permissions: for the **owner** (u), the **group** (g) and **others** (o). Each set has **read** (r), **write** (w) and **execute** (x).

```bash run
cd "$(mktemp -d)"
touch notes.txt
chmod 640 notes.txt
stat -c "%A %a %n" notes.txt
```

```output
-rw-r----- 640 notes.txt
```

![rw-r----- means owner: read+write, group: read, others: nothing](images/permissions.svg)

In octal, r = 4, w = 2 and x = 1, added up per set: `640` = `rw-` (6) `r--` (4) `---` (0).

## Changing permissions

```bash run
cd "$(mktemp -d)"
printf '#!/usr/bin/env bash\necho "the script ran"\n' > hello.sh
./hello.sh 2>/dev/null || echo "not executable yet"
chmod +x hello.sh              # add execute for everyone
./hello.sh
chmod u=rwx,go=rx hello.sh     # symbolic form: same as 755
stat -c "%A %a" hello.sh
```

```output
not executable yet
the script ran
-rwxr-xr-x 755
```

| Common modes | Meaning |
|---|---|
| `644` `rw-r--r--` | normal file |
| `600` `rw-------` | private file (keys, `.env`) |
| `755` `rwxr-xr-x` | program or directory |
| `700` `rwx------` | private directory |

`chown user:group file` changes the owner (usually needs `sudo`). `sudo command` runs one command as the administrator; use it only when you must.

## Processes

Every running program is a **process** with a numeric **PID**.

| Command | Does |
|---|---|
| `ps aux` | list all processes |
| `top` / `htop` | live view of processes and CPU use |
| `kill PID` | ask a process to stop (`kill -9` forces it) |
| `cmd &` | run a command in the background |
| `jobs`, `fg`, `bg` | manage background jobs in this shell |

```bash run
sleep 30 &
pid=$!                          # $! is the PID of the last background command
echo "started a background job"
kill "$pid"
wait "$pid" 2>/dev/null
echo "stopped it; status $?"
```

```output
started a background job
stopped it; status 143
```

Status `143` is 128 + 15: the process was ended by signal 15, `SIGTERM`, which is what `kill` sends by default.

```quiz
? What does chmod 600 give?
* Read and write for the owner only
- Read for everyone
- Full access for everyone

? In `rwxr-x---`, what can the group do?
- Everything
* Read and execute
- Nothing

? What does `$!` hold?
* The PID of the last command started in the background
- The exit status of the last command
- The script's own PID
```

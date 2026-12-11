//! Supervision of long-lived helper processes (language servers, debug
//! adapters): start timeout, a request watchdog, restarts with exponential
//! backoff (at most N per time window, then a clear "stopped" message), and
//! killing the whole process group / tree so no helper outlives the IDE.
//!
//! The pieces are plain data plus a few process helpers, so the app layer
//! wraps its existing launch code with them (`lsp_supervisor`,
//! `dap_supervisor` in `daedalus-app`) and the policy is unit-tested here
//! without egui. Std only, no `unsafe`: on Unix a child gets its own process
//! group through [`std::os::unix::process::CommandExt::process_group`] and
//! the group is signalled with the system `kill`; on Windows `taskkill /T`
//! ends the tree.

use std::collections::VecDeque;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Limits for one kind of supervised process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    /// From spawn until the handshake (LSP `initialize`, DAP's first
    /// message) is answered; longer counts as a hang (killed, restarted).
    pub start_timeout: Duration,
    /// A request without any answer for this long counts as unanswered.
    pub request_timeout: Duration,
    /// Unanswered requests in a row after which the process is treated as
    /// hung and restarted.
    pub hung_after: u32,
    /// Restarts allowed within `window`; one more crash gives up.
    pub max_restarts: u32,
    pub window: Duration,
    /// First restart delay; doubles per crash in the window, up to `backoff_max`.
    pub backoff_base: Duration,
    pub backoff_max: Duration,
}

impl Policy {
    /// Language servers: restart up to 5 times in 3 minutes.
    pub const LSP: Policy = Policy {
        start_timeout: Duration::from_secs(60),
        request_timeout: Duration::from_secs(30),
        hung_after: 3,
        max_restarts: 5,
        window: Duration::from_secs(180),
        backoff_base: Duration::from_millis(500),
        backoff_max: Duration::from_secs(16),
    };

    /// Debug adapters: a crashed session is not restarted (the program's
    /// state is gone); the session ends with a message instead.
    pub const DAP: Policy = Policy {
        start_timeout: Duration::from_secs(20),
        request_timeout: Duration::from_secs(30),
        hung_after: 1,
        max_restarts: 0,
        window: Duration::from_secs(60),
        backoff_base: Duration::from_millis(500),
        backoff_max: Duration::from_secs(1),
    };

    /// Delay before restart number `attempt` (1-based).
    pub fn backoff(&self, attempt: u32) -> Duration {
        let factor = 1u32 << attempt.saturating_sub(1).min(16);
        self.backoff_base
            .saturating_mul(factor)
            .min(self.backoff_max)
    }
}

/// Where a supervised process is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Spawned; waiting for the handshake since the instant.
    Starting(Instant),
    Ready,
    /// Crashed; restart number `attempt` is due at the instant.
    Backoff {
        until: Instant,
        attempt: u32,
    },
    /// Crashed too often; not restarted again.
    GaveUp,
}

/// What to do after a crash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Restart { after: Duration, attempt: u32 },
    GiveUp(String),
}

/// Restart bookkeeping for one process.
#[derive(Clone, Debug)]
pub struct Supervisor {
    pub policy: Policy,
    pub phase: Phase,
    crashes: VecDeque<Instant>,
}

impl Supervisor {
    pub fn new(policy: Policy, now: Instant) -> Self {
        Self {
            policy,
            phase: Phase::Starting(now),
            crashes: VecDeque::new(),
        }
    }

    /// A (re)spawn succeeded.
    pub fn started(&mut self, now: Instant) {
        self.phase = Phase::Starting(now);
    }

    /// The handshake was answered.
    pub fn ready(&mut self) {
        if matches!(self.phase, Phase::Starting(_)) {
            self.phase = Phase::Ready;
        }
    }

    /// Still starting after the policy's start timeout.
    pub fn start_timed_out(&self, now: Instant) -> bool {
        matches!(self.phase, Phase::Starting(t) if now.duration_since(t) >= self.policy.start_timeout)
    }

    /// The process died (or was killed as hung): restart later or give up.
    pub fn crashed(&mut self, now: Instant, why: &str) -> Verdict {
        while self
            .crashes
            .front()
            .is_some_and(|t| now.duration_since(*t) > self.policy.window)
        {
            self.crashes.pop_front();
        }
        self.crashes.push_back(now);
        let n = self.crashes.len() as u32;
        if n > self.policy.max_restarts {
            self.phase = Phase::GaveUp;
            let why = if why.is_empty() { "exited" } else { why };
            let msg = if self.policy.max_restarts == 0 {
                format!("stopped ({why})")
            } else {
                format!(
                    "stopped after {n} crashes in {} ({why}); reopen the project to try again",
                    human(self.policy.window)
                )
            };
            return Verdict::GiveUp(msg);
        }
        let after = self.policy.backoff(n);
        self.phase = Phase::Backoff {
            until: now + after,
            attempt: n,
        };
        Verdict::Restart { after, attempt: n }
    }

    /// A restart is due now.
    pub fn due(&self, now: Instant) -> bool {
        matches!(self.phase, Phase::Backoff { until, .. } if now >= until)
    }

    /// Status-bar text for a restart that is waiting.
    pub fn restarting_text(&self, why: &str) -> String {
        let (attempt, max) = match self.phase {
            Phase::Backoff { attempt, .. } => (attempt, self.policy.max_restarts),
            _ => (0, self.policy.max_restarts),
        };
        if why.is_empty() {
            format!("restarting… (attempt {attempt} of {max})")
        } else {
            format!("restarting… (attempt {attempt} of {max}; {why})")
        }
    }
}

fn human(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 120 && s.is_multiple_of(60) {
        format!("{} min", s / 60)
    } else {
        format!("{s} s")
    }
}

/// Requests in flight and when each was sent.
#[derive(Clone, Debug)]
pub struct Watchdog<K> {
    pub timeout: Duration,
    pending: Vec<(K, Instant)>,
    /// Requests that expired since the last answer.
    unanswered_in_row: u32,
}

impl<K: PartialEq + Clone> Watchdog<K> {
    pub fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            pending: Vec::new(),
            unanswered_in_row: 0,
        }
    }

    pub fn sent(&mut self, key: K, now: Instant) {
        self.pending.retain(|(k, _)| *k != key);
        self.pending.push((key, now));
    }

    /// An answer arrived; true if it was being watched.
    pub fn answered(&mut self, key: &K) -> bool {
        let before = self.pending.len();
        self.pending.retain(|(k, _)| k != key);
        let hit = self.pending.len() != before;
        if hit {
            self.unanswered_in_row = 0;
        }
        hit
    }

    /// Any sign of life from the process resets the hang count.
    pub fn alive(&mut self) {
        self.unanswered_in_row = 0;
    }

    /// Requests older than the timeout (removed from the watch list).
    pub fn expired(&mut self, now: Instant) -> Vec<K> {
        let mut out = Vec::new();
        self.pending.retain(|(k, t)| {
            let late = now.duration_since(*t) >= self.timeout;
            if late {
                out.push(k.clone());
            }
            !late
        });
        self.unanswered_in_row += out.len() as u32;
        out
    }

    pub fn unanswered_in_row(&self) -> u32 {
        self.unanswered_in_row
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.unanswered_in_row = 0;
    }
}

// ---- Processes ---------------------------------------------------------------

/// Make `cmd` start in its own process group (Unix), so [`kill_tree`] ends
/// everything it starts. No-op elsewhere.
pub fn own_group(cmd: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    cmd
}

/// A child that is killed with its whole tree when dropped (IDE close,
/// panic unwinding), so no helper is orphaned.
#[derive(Debug)]
pub struct TreeChild {
    child: Child,
    reaped: bool,
}

impl TreeChild {
    /// Spawn `cmd` in its own process group.
    pub fn spawn(cmd: &mut Command) -> std::io::Result<Self> {
        let child = own_group(cmd).spawn()?;
        Ok(Self {
            child,
            reaped: false,
        })
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn child_mut(&mut self) -> &mut Child {
        &mut self.child
    }

    /// `Ok(true)` once it has exited (and been reaped).
    pub fn exited(&mut self) -> bool {
        if self.reaped {
            return true;
        }
        if let Ok(Some(_)) = self.child.try_wait() {
            self.reaped = true;
        }
        self.reaped
    }

    /// Wait up to `grace` for a clean exit, then kill the tree.
    pub fn stop(&mut self, grace: Duration) {
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            if self.exited() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        self.kill();
    }

    /// Kill the process group / tree, then the child, and reap it. Members
    /// of the group (grandchildren) are killed even when the leader is
    /// already gone, as long as it has not been reaped.
    pub fn kill(&mut self) {
        if self.reaped {
            // The leader exited on its own (a crash) and was reaped; what
            // it started may still run in its group. A pid is never reused
            // while a group with that id has members, so the group can be
            // signalled directly (Linux, where /proc shows the members).
            #[cfg(target_os = "linux")]
            {
                let pgid = self.child.id();
                if group_has_others(pgid)
                    && let Some(args) = group_kill_args(pgid, process_group_of("self"), "KILL")
                {
                    let _ = crate::lsp::tool_command("kill")
                        .args(args)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
            }
            return;
        }
        kill_tree_pid(self.child.id());
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.reaped = true;
    }
}

impl Drop for TreeChild {
    fn drop(&mut self) {
        self.kill();
    }
}

/// End `child` and what it started (see [`kill_tree_pid`]), then reap it.
pub fn kill_tree(child: &mut Child) {
    kill_tree_pid(child.id());
    let _ = child.kill();
    let _ = child.wait();
}

/// Signal the process group (Unix: TERM, then KILL after 150 ms) or tree
/// (Windows) led by `pid`. The caller then kills and reaps `pid` itself.
/// Only signals a group that `pid` really leads, never our own group or -1.
pub fn kill_tree_pid(pid: u32) {
    #[cfg(unix)]
    {
        if signal_group(pid, "TERM") {
            let deadline = Instant::now() + Duration::from_millis(150);
            while Instant::now() < deadline && group_has_others(pid) {
                std::thread::sleep(Duration::from_millis(15));
            }
            signal_group(pid, "KILL");
        }
    }
    #[cfg(windows)]
    {
        // Before `kill`: taskkill finds the tree through the live parent.
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = crate::lsp::tool_command("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}

/// Some process other than a zombie leader is still in group `pgid`
/// (Linux; elsewhere assume yes so KILL follows).
#[cfg(unix)]
fn group_has_others(pgid: u32) -> bool {
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return true;
    };
    for e in dir.flatten() {
        let name = e.file_name();
        let Some(pid) = name
            .to_str()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            && let Some(rest) = stat.rfind(')').and_then(|i| stat.get(i + 1..))
        {
            let mut f = rest.split_whitespace();
            let state = f.next().unwrap_or("");
            let pg: Option<u32> = f.nth(1).and_then(|s| s.parse().ok());
            if pg == Some(pgid) && state != "Z" {
                return true;
            }
        }
    }
    false
}

/// Process group of `pid` ("self" for this process): field 5 of
/// `/proc/<pid>/stat` on Linux, `ps -o pgid=` where there is no /proc
/// (macOS, the BSDs).
#[cfg(unix)]
pub fn process_group_of(pid: &str) -> Option<u32> {
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        // The command name may contain spaces; fields resume after the last ')'.
        let rest = stat.get(stat.rfind(')')? + 1..)?;
        return rest.split_whitespace().nth(2)?.parse().ok();
    }
    let pid = if pid == "self" {
        std::process::id().to_string()
    } else {
        pid.to_owned()
    };
    let out = crate::lsp::tool_command("ps")
        .args(["-o", "pgid=", "-p", &pid])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

/// Arguments for `kill` that send `signal` to process group `pgid`, or
/// `None` when that would be unsafe. procps-ng 4.0.4 parses
/// `kill -TERM -<pgid>` as `kill(-1, SIGTERM)` (every process the user
/// owns, which logs the desktop out), so the signal goes through `-s` and
/// the group after `--`.
#[cfg(unix)]
pub fn group_kill_args(pgid: u32, own_group: Option<u32>, signal: &str) -> Option<Vec<String>> {
    if pgid <= 1 || Some(pgid) == own_group {
        return None;
    }
    Some(vec![
        "-s".into(),
        signal.into(),
        "--".into(),
        format!("-{pgid}"),
    ])
}

/// Send `signal` to the group led by `pid`. Only when `pid` really leads
/// its own group, never our group or -1. True if it was sent.
#[cfg(unix)]
pub fn signal_group(pid: u32, signal: &str) -> bool {
    if process_group_of(&pid.to_string()) != Some(pid) {
        return false;
    }
    let Some(args) = group_kill_args(pid, process_group_of("self"), signal) else {
        return false;
    };
    crate::lsp::tool_command("kill")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fast() -> Policy {
        Policy {
            start_timeout: Duration::from_millis(200),
            request_timeout: Duration::from_millis(100),
            hung_after: 2,
            max_restarts: 3,
            window: Duration::from_secs(60),
            backoff_base: Duration::from_millis(10),
            backoff_max: Duration::from_millis(40),
        }
    }

    #[test]
    fn backoff_doubles_and_is_capped() {
        let p = fast();
        assert_eq!(p.backoff(1), Duration::from_millis(10));
        assert_eq!(p.backoff(2), Duration::from_millis(20));
        assert_eq!(p.backoff(3), Duration::from_millis(40));
        assert_eq!(p.backoff(30), Duration::from_millis(40));
        assert_eq!(Policy::LSP.backoff(1), Duration::from_millis(500));
    }

    #[test]
    fn restarts_until_the_window_budget_is_spent_then_gives_up() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(fast(), t0);
        for attempt in 1..=3 {
            let v = s.crashed(t0, "boom");
            assert_eq!(
                v,
                Verdict::Restart {
                    after: fast().backoff(attempt),
                    attempt
                }
            );
            assert!(
                s.restarting_text("boom")
                    .contains(&format!("attempt {attempt} of 3"))
            );
            assert!(!s.due(t0));
            assert!(s.due(t0 + Duration::from_secs(1)));
            s.started(t0);
        }
        match s.crashed(t0, "boom") {
            Verdict::GiveUp(m) => {
                assert!(m.starts_with("stopped after 4 crashes"), "{m}");
                assert!(m.contains("boom"));
            }
            v => panic!("{v:?}"),
        }
        assert_eq!(s.phase, Phase::GaveUp);
        assert!(!s.due(t0 + Duration::from_secs(10)));
    }

    #[test]
    fn old_crashes_leave_the_window() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(fast(), t0);
        for _ in 0..3 {
            s.crashed(t0, "");
        }
        // A minute later the budget is back.
        let later = t0 + Duration::from_secs(61);
        assert_eq!(
            s.crashed(later, ""),
            Verdict::Restart {
                after: Duration::from_millis(10),
                attempt: 1
            }
        );
    }

    #[test]
    fn dap_policy_never_restarts() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(Policy::DAP, t0);
        assert_eq!(
            s.crashed(t0, "exited"),
            Verdict::GiveUp("stopped (exited)".into())
        );
    }

    #[test]
    fn start_timeout_and_ready() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(fast(), t0);
        assert!(!s.start_timed_out(t0));
        assert!(s.start_timed_out(t0 + Duration::from_millis(250)));
        s.ready();
        assert_eq!(s.phase, Phase::Ready);
        assert!(!s.start_timed_out(t0 + Duration::from_secs(5)));
    }

    #[test]
    fn watchdog_expires_unanswered_requests() {
        let t0 = Instant::now();
        let mut w = Watchdog::new(Duration::from_millis(100));
        w.sent(1u64, t0);
        w.sent(2, t0 + Duration::from_millis(50));
        assert!(w.answered(&2));
        assert!(!w.answered(&2));
        assert!(w.expired(t0 + Duration::from_millis(99)).is_empty());
        assert_eq!(w.expired(t0 + Duration::from_millis(100)), vec![1]);
        assert_eq!(w.unanswered_in_row(), 1);
        assert!(w.is_empty());
        w.alive();
        assert_eq!(w.unanswered_in_row(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn group_kill_never_targets_everything() {
        let term = |pgid, own| group_kill_args(pgid, own, "TERM");
        assert_eq!(
            term(4242, Some(100)),
            Some(vec![
                "-s".into(),
                "TERM".into(),
                "--".into(),
                "-4242".into()
            ])
        );
        // Never -1 / -0 (every process), init's group, or our own group.
        assert_eq!(term(0, Some(100)), None);
        assert_eq!(term(1, Some(100)), None);
        assert_eq!(term(100, Some(100)), None);
    }

    #[cfg(target_os = "linux")]
    fn alive(pid: u32) -> bool {
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|s| {
                let rest = s.get(s.rfind(')')? + 1..)?.to_owned();
                rest.split_whitespace().next().map(|st| st != "Z")
            })
            .unwrap_or(false)
    }

    /// A fake server that starts a grandchild (which ignores TERM) and
    /// prints its pid: dropping the TreeChild ends both, no orphan left.
    #[cfg(target_os = "linux")]
    #[test]
    fn dropping_a_tree_child_kills_grandchildren() {
        use std::io::BufRead;
        let mut cmd = crate::lsp::tool_command("sh");
        cmd.args([
            "-c",
            "sh -c 'trap \"\" TERM; while :; do sleep 1; done' & echo $!; wait",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        let mut child = TreeChild::spawn(&mut cmd).unwrap();
        let out = child.child_mut().stdout.take().unwrap();
        let mut line = String::new();
        std::io::BufReader::new(out).read_line(&mut line).unwrap();
        let grandchild: u32 = line.trim().parse().unwrap();
        assert!(alive(grandchild));
        assert_eq!(process_group_of(&grandchild.to_string()), Some(child.id()));
        drop(child);
        let deadline = Instant::now() + Duration::from_secs(3);
        while alive(grandchild) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!alive(grandchild), "grandchild {grandchild} survived");
    }

    /// The leader crashed (and was reaped) but left a child in its group:
    /// `kill` still ends that child.
    #[cfg(target_os = "linux")]
    #[test]
    fn crashed_leader_leaves_no_children_running() {
        use std::io::BufRead;
        let mut cmd = crate::lsp::tool_command("sh");
        cmd.args(["-c", "sleep 30 & echo $!; exit 1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = TreeChild::spawn(&mut cmd).unwrap();
        let out = child.child_mut().stdout.take().unwrap();
        let mut line = String::new();
        std::io::BufReader::new(out).read_line(&mut line).unwrap();
        let grandchild: u32 = line.trim().parse().unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !child.exited() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(child.exited());
        assert!(alive(grandchild));
        child.kill();
        let deadline = Instant::now() + Duration::from_secs(3);
        while alive(grandchild) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!alive(grandchild), "orphan {grandchild} survived");
    }

    /// A crash-looping fake server under the LSP-style loop: restarted with
    /// backoff until the budget is spent, then a clear stopped message.
    #[cfg(unix)]
    #[test]
    fn crash_looping_server_is_restarted_then_given_up() {
        let policy = fast();
        let mut sup = Supervisor::new(policy, Instant::now());
        let spawn = || {
            let mut cmd = crate::lsp::tool_command("sh");
            cmd.args(["-c", "echo starting >&2; exit 3"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            TreeChild::spawn(&mut cmd).unwrap()
        };
        let mut child = Some(spawn());
        let mut spawns = 1;
        let mut texts = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        let given_up = loop {
            assert!(Instant::now() < deadline, "supervisor never gave up");
            let now = Instant::now();
            if let Some(c) = &mut child {
                if c.exited() {
                    child = None;
                    match sup.crashed(now, "exit code 3") {
                        Verdict::Restart { .. } => texts.push(sup.restarting_text("exit code 3")),
                        Verdict::GiveUp(m) => break m,
                    }
                }
            } else if sup.due(now) {
                child = Some(spawn());
                spawns += 1;
                sup.started(now);
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(spawns, 4, "first start + 3 restarts");
        assert_eq!(texts.len(), 3);
        assert!(texts[0].starts_with("restarting… (attempt 1 of 3"));
        assert!(given_up.contains("stopped after 4 crashes"), "{given_up}");
    }
}

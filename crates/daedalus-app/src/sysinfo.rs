//! Process memory for the status bar (Linux via /proc; elsewhere unknown).

/// (resident MiB, total system MiB); zeros where unavailable.
pub fn memory_mb() -> (u64, u64) {
    #[cfg(target_os = "linux")]
    {
        let rss = std::fs::read_to_string("/proc/self/statm")
            .ok()
            .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
            .map(|pages| pages * 4096 / (1024 * 1024))
            .unwrap_or(0);
        let total = std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("MemTotal:"))?
                    .split_whitespace()
                    .nth(1)?
                    .parse::<u64>()
                    .ok()
            })
            .map(|kb| kb / 1024)
            .unwrap_or(0);
        (rss, total)
    }
    #[cfg(not(target_os = "linux"))]
    {
        // placeholder: memory readout for macOS/Windows not implemented
        (0, 0)
    }
}

/// Toolchains for Project Structure › SDKs: path on PATH and the first line
/// of `--version` (each probed on its own thread, 6 s limit).
pub fn probe_sdks() -> Vec<daedalus_core::structure::Sdk> {
    use daedalus_core::structure::{SDK_TOOLS, Sdk, version_line};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let handles: Vec<_> = SDK_TOOLS
        .iter()
        .map(|&(name, exe, flag)| {
            std::thread::spawn(move || {
                let Some(path) = daedalus_core::state::which(exe) else {
                    return Sdk {
                        name,
                        path: None,
                        version: String::new(),
                    };
                };
                let version = Command::new(&path)
                    .arg(flag)
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .ok()
                    .and_then(|mut child| {
                        let deadline = Instant::now() + Duration::from_secs(6);
                        loop {
                            match child.try_wait() {
                                Ok(Some(_)) => break,
                                Ok(None) if Instant::now() < deadline => {
                                    std::thread::sleep(Duration::from_millis(25))
                                }
                                _ => {
                                    let _ = child.kill();
                                    let _ = child.wait();
                                    return None;
                                }
                            }
                        }
                        let out = child.wait_with_output().ok()?;
                        let text = format!(
                            "{}\n{}",
                            String::from_utf8_lossy(&out.stdout),
                            String::from_utf8_lossy(&out.stderr)
                        );
                        Some(version_line(&text))
                    })
                    .unwrap_or_else(|| "unknown".into());
                Sdk {
                    name,
                    path: Some(path),
                    version,
                }
            })
        })
        .collect();
    handles.into_iter().filter_map(|h| h.join().ok()).collect()
}

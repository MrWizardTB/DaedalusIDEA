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

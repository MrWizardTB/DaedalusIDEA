//! Linux: load only the Vulkan driver of the GPU in use.
//!
//! eframe's default renderer opens a Vulkan instance *and* a GL one, and the
//! Vulkan loader opens the driver of every GPU vendor installed; Mesa's
//! software drivers bring LLVM with them. Measured on 4.3.1 (Intel, Mesa
//! 25.2): about 136 MB idle by default, 63 MB with Vulkan only and only the
//! present GPU's driver (docs/v5-debuggers-and-performance.md).
//!
//! The loader reads its driver list from the environment when the renderer
//! starts, and the workspace forbids `unsafe` (`std::env::set_var` is unsafe
//! in Rust 2024), so the IDE starts itself again once with the variables set
//! ([`prepare`]). Nothing changes when: a GPU is not recognised, a driver
//! manifest is missing, the user set any Vulkan/wgpu variable, or
//! `DAEDALUS_GPU=all`. If the renderer then cannot start, the IDE starts
//! again with the default renderer ([`fallback`]).

#[cfg_attr(not(target_os = "linux"), allow(unused_imports))]
use std::path::{Path, PathBuf};

/// `selected` (drivers chosen here), `fallback` (default renderer after a
/// failure), or the user's `all` (never choose).
const MARK: &str = "DAEDALUS_GPU";

/// Set by the user: then the driver choice is theirs.
#[cfg(target_os = "linux")]
const USER_VARS: &[&str] = &[
    "WGPU_BACKEND",
    "VK_DRIVER_FILES",
    "VK_ICD_FILENAMES",
    "VK_ADD_DRIVER_FILES",
    "VK_LOADER_DRIVERS_SELECT",
    "VK_LOADER_DRIVERS_DISABLE",
];

/// `cmd` without the variables the IDE set on itself (see
/// [`daedalus_core::lsp::RENDERER_ENV`]).
pub fn clean(mut cmd: std::process::Command) -> std::process::Command {
    for k in daedalus_core::lsp::renderer_env_to_remove() {
        cmd.env_remove(k);
    }
    cmd
}

/// Vulkan driver manifest names (`<name>.json`, `<name>.<arch>.json`) for a
/// kernel DRM driver; empty when unknown.
fn manifests_for(driver: &str) -> &'static [&'static str] {
    match driver {
        // hasvk: Intel Gen7/8 (Haswell, Broadwell); anv: Gen9 and later.
        "i915" => &["intel_icd", "intel_hasvk_icd"],
        "xe" => &["intel_icd"],
        "amdgpu" | "radeon" => &["radeon_icd"],
        "nouveau" => &["nouveau_icd"],
        "nvidia" => &["nvidia_icd"],
        "virtio_gpu" | "virtio-gpu" => &["virtio_icd"],
        _ => &[],
    }
}

/// The manifest's arch suffix for this build (`intel_icd.x86_64.json`).
fn manifest_arch(rust_arch: &str) -> &str {
    match rust_arch {
        "x86" => "i686",
        a => a,
    }
}

/// The driver manifests to load for GPUs using `drivers`, picked from
/// `available` manifest files; `None` (load everything, as before) when there
/// is no GPU, a driver is not recognised, or one has no manifest.
pub fn select(drivers: &[String], available: &[PathBuf], rust_arch: &str) -> Option<Vec<PathBuf>> {
    if drivers.is_empty() {
        return None;
    }
    let arch = manifest_arch(rust_arch);
    let mut chosen = Vec::new();
    for driver in drivers {
        let names = manifests_for(driver);
        if names.is_empty() {
            return None;
        }
        let found: Vec<&PathBuf> = available
            .iter()
            .filter(|p| {
                let Some(file) = p.file_name().and_then(|f| f.to_str()) else {
                    return false;
                };
                let Some(stem) = file.strip_suffix(".json") else {
                    return false;
                };
                let (name, file_arch) = stem.split_once('.').unwrap_or((stem, ""));
                names.contains(&name) && (file_arch.is_empty() || file_arch == arch)
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        chosen.extend(found.into_iter().cloned());
    }
    chosen.sort();
    chosen.dedup();
    Some(chosen)
}

/// Kernel drivers of the GPUs (`/sys/class/drm/cardN/device/driver`).
#[cfg(target_os = "linux")]
fn gpu_drivers(drm: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(drm)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            n.strip_prefix("card")
                .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
        })
        .filter_map(|e| std::fs::read_link(e.path().join("device").join("driver")).ok())
        .filter_map(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Every Vulkan driver manifest in the loader's standard folders.
#[cfg(target_os = "linux")]
fn manifests() -> Vec<PathBuf> {
    let list = |var: &str, default: &str| -> Vec<PathBuf> {
        let v = std::env::var_os(var).filter(|v| !v.is_empty());
        std::env::split_paths(&v.unwrap_or_else(|| default.into())).collect()
    };
    let mut dirs: Vec<PathBuf> = list("XDG_CONFIG_DIRS", "/etc/xdg");
    dirs.push("/etc".into());
    dirs.extend(list("XDG_DATA_DIRS", "/usr/local/share:/usr/share"));
    if let Some(h) = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local").join("share")))
    {
        dirs.push(h);
    }
    dirs.iter()
        .flat_map(|d| {
            std::fs::read_dir(d.join("vulkan").join("icd.d"))
                .into_iter()
                .flatten()
                .flatten()
        })
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect()
}

/// At the start of `main`: start the IDE again with only this GPU's Vulkan
/// driver, unless that is already done, not wanted or not possible. Returns
/// only when the IDE should go on starting in this process.
#[cfg(target_os = "linux")]
pub fn prepare() {
    use std::os::unix::process::CommandExt;
    if std::env::var_os(MARK).is_some() || USER_VARS.iter().any(|v| std::env::var_os(v).is_some()) {
        return;
    }
    let Some(files) = select(
        &gpu_drivers(Path::new("/sys/class/drm")),
        &manifests(),
        std::env::consts::ARCH,
    ) else {
        return;
    };
    let (Ok(list), Ok(exe)) = (std::env::join_paths(&files), std::env::current_exe()) else {
        return;
    };
    let mut args = std::env::args_os();
    let mut cmd = std::process::Command::new(exe);
    if let Some(arg0) = args.next() {
        cmd.arg0(arg0);
    }
    let err = cmd
        .args(args)
        .env(MARK, "selected")
        .env("WGPU_BACKEND", "vulkan")
        .env("VK_DRIVER_FILES", &list)
        .env("VK_ICD_FILENAMES", &list)
        .exec();
    // `exec` only returns on failure: go on with the default renderer.
    eprintln!("daedalus: could not restart with the GPU driver chosen: {err}");
}

#[cfg(not(target_os = "linux"))]
pub fn prepare() {}

/// After `run_native` failed: when the renderer could not start with the
/// chosen driver, start again with the default renderer. Returns when there
/// is nothing to retry (the caller then reports `err`).
pub fn fallback(err: &eframe::Error) {
    #[cfg(target_os = "linux")]
    if matches!(err, eframe::Error::Wgpu(_))
        && std::env::var_os(MARK).is_some_and(|v| v == "selected")
    {
        use std::os::unix::process::CommandExt;
        eprintln!("daedalus: the GPU renderer did not start ({err}); trying the default renderer");
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut args = std::env::args_os();
        let mut cmd = std::process::Command::new(exe);
        if let Some(arg0) = args.next() {
            cmd.arg0(arg0);
        }
        let e = cmd
            .args(args)
            .env(MARK, "fallback")
            .env_remove("WGPU_BACKEND")
            .env_remove("VK_DRIVER_FILES")
            .env_remove("VK_ICD_FILENAMES")
            .exec();
        eprintln!("daedalus: could not restart: {e}");
    }
    #[cfg(not(target_os = "linux"))]
    let _ = err;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|n| Path::new("/usr/share/vulkan/icd.d").join(n))
            .collect()
    }
    fn names(v: Option<Vec<PathBuf>>) -> Option<Vec<String>> {
        v.map(|v| {
            v.iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        })
    }
    const ALL: &[&str] = &[
        "intel_icd.json",
        "intel_hasvk_icd.json",
        "radeon_icd.json",
        "nouveau_icd.json",
        "lvp_icd.json",
        "asahi_icd.json",
        "virtio_icd.json",
    ];

    #[test]
    fn picks_only_the_present_gpus_drivers() {
        let d = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(
            names(select(&d(&["i915"]), &paths(ALL), "x86_64")),
            Some(vec!["intel_hasvk_icd.json".into(), "intel_icd.json".into()])
        );
        assert_eq!(
            names(select(&d(&["amdgpu"]), &paths(ALL), "x86_64")),
            Some(vec!["radeon_icd.json".into()])
        );
        // Hybrid laptop: both GPUs' drivers.
        assert_eq!(
            names(select(&d(&["amdgpu", "xe"]), &paths(ALL), "x86_64")),
            Some(vec!["intel_icd.json".into(), "radeon_icd.json".into()])
        );
    }

    #[test]
    fn leaves_everything_loaded_when_unsure() {
        let d = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // No GPU (a VM without one), an unknown driver, or a missing manifest.
        assert_eq!(select(&[], &paths(ALL), "x86_64"), None);
        assert_eq!(select(&d(&["vmwgfx"]), &paths(ALL), "x86_64"), None);
        assert_eq!(
            select(&d(&["i915", "mystery"]), &paths(ALL), "x86_64"),
            None
        );
        assert_eq!(select(&d(&["nvidia"]), &paths(ALL), "x86_64"), None);
    }

    #[test]
    fn matches_the_manifest_arch() {
        let d = vec!["amdgpu".to_string()];
        let files = paths(&["radeon_icd.x86_64.json", "radeon_icd.i686.json"]);
        assert_eq!(
            names(select(&d, &files, "x86_64")),
            Some(vec!["radeon_icd.x86_64.json".into()])
        );
        assert_eq!(
            names(select(&d, &files, "x86")),
            Some(vec!["radeon_icd.i686.json".into()])
        );
        assert_eq!(select(&d, &files, "aarch64"), None);
    }
}

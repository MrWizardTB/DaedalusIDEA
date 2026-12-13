//! Automatic updates: the feed every Daedalus IDE and Daedalus HUB reads
//! (`updates.json` on the website), version comparison, and installing a
//! release after its SHA-256 matches the release's `SHA256SUMS.txt`.
//!
//! Network access only through the system `curl` over HTTPS (the same as
//! the toolchain installer), only when the user allowed the startup check
//! (Settings › Appearance & Behavior › Updates) or asked (Help › Check for
//! Updates…). Installing always needs a click on Update.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

/// The update feed, written by the website build (`website-next`).
pub const FEED_URL: &str = "https://mrwizardtb.github.io/updates.json";

/// Feed schema this build understands.
const SCHEMA: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Feed {
    pub schema: u32,
    pub latest: String,
    pub products: BTreeMap<String, Product>,
    pub releases: Vec<Release>,
    /// `beta` / `alpha` → slug → the product's newer prerelease on that
    /// channel. `products` stays the Stable channel (and what clients
    /// before 5.0 read).
    pub channels: BTreeMap<String, BTreeMap<String, Product>>,
}

/// Release channels, most stable first (Settings › Tools › Updates).
pub const CHANNELS: [&str; 3] = ["stable", "beta", "alpha"];

/// The channel a version belongs to: `5.0.0-alpha.2` → alpha,
/// `5.0.0-beta.1` / `-rc.1` → beta, `4.3.1` → stable.
pub fn channel_of(version: &str) -> &'static str {
    match pre_release(version) {
        None => "stable",
        Some(p) if p.starts_with("alpha") => "alpha",
        Some(_) => "beta",
    }
}

/// The channel to follow: the user's choice, or (none made) the running
/// version's own channel, so a beta build keeps getting betas.
pub fn effective_channel<'a>(chosen: &'a str, current: &str) -> &'a str {
    if CHANNELS.contains(&chosen) {
        chosen
    } else {
        channel_of(current)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Product {
    pub name: String,
    pub repo: String,
    pub version: String,
    pub page: String,
    /// URL of the release's `SHA256SUMS.txt`.
    pub sums: String,
    /// `windows` / `macos` / `linux` → installer.
    pub downloads: BTreeMap<String, Asset>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Asset {
    pub url: String,
    pub file: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub title: String,
    pub summary: String,
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Note {
    /// `new`, `better`, `fixed` or `security`.
    pub kind: String,
    /// An edition slug, `all`, `hub`, `plugins`, …
    #[serde(rename = "where")]
    pub place: String,
    pub text: String,
}

/// A newer version of this product, with the notes that concern it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub slug: String,
    pub name: String,
    pub current: String,
    pub version: String,
    /// Releases newer than `current`, newest first, notes filtered to this
    /// product (and `all`).
    pub releases: Vec<Release>,
    pub page: String,
    pub sums: String,
    /// Installer for this OS, if the release has one.
    pub asset: Option<Asset>,
}

/// `4.1.0` → (4, 1, 0); a leading `v` and a pre-release suffix are ignored.
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let core = s.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    let major = it.next()??;
    let minor = it.next().unwrap_or(Some(0))?;
    let patch = it.next().unwrap_or(Some(0))?;
    Some((major, minor, patch))
}

/// `candidate` is a strictly newer version than `current`. A pre-release
/// comes before its release (5.0.0-alpha.1 < 5.0.0), and pre-releases are
/// ordered part by part, numbers as numbers (alpha.2 < alpha.10 < beta.1).
pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(a), Some(b)) if a != b => a > b,
        (Some(_), Some(_)) => pre_release_cmp(pre_release(candidate), pre_release(current)).is_gt(),
        _ => false,
    }
}

/// The part after `-` (before any `+build`), if any.
fn pre_release(v: &str) -> Option<&str> {
    let v = v.trim().split('+').next().unwrap_or("");
    v.split_once('-').map(|(_, p)| p).filter(|p| !p.is_empty())
}

fn pre_release_cmp(a: Option<&str>, b: Option<&str>) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let (mut x, mut y) = (a.split('.'), b.split('.'));
            loop {
                match (x.next(), y.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(p), Some(q)) => {
                        let o = match (p.parse::<u64>(), q.parse::<u64>()) {
                            (Ok(m), Ok(n)) => m.cmp(&n),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => p.cmp(q),
                        };
                        if o.is_ne() {
                            return o;
                        }
                    }
                }
            }
        }
    }
}

/// `windows`, `macos` or `linux`: the key in `Product::downloads`.
pub fn current_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// The update for product `slug` running `current` on `channel`, if the
/// feed has a newer one. Beta also takes stable releases, alpha both: the
/// newest wins (5.0.0 > 5.0.0-beta.2).
pub fn evaluate(
    feed: &Feed,
    slug: &str,
    current: &str,
    os: &str,
    channel: &str,
) -> Option<UpdateInfo> {
    if feed.schema > SCHEMA {
        return None;
    }
    let mut product: Option<&Product> = feed.products.get(slug);
    let wanted: &[&str] = match channel {
        "alpha" => &["beta", "alpha"],
        "beta" => &["beta"],
        _ => &[],
    };
    for ch in wanted {
        if let Some(p) = feed.channels.get(*ch).and_then(|m| m.get(slug))
            && product.is_none_or(|q| is_newer(&p.version, &q.version))
        {
            product = Some(p);
        }
    }
    let product = product?;
    if !is_newer(&product.version, current) {
        return None;
    }
    let releases = feed
        .releases
        .iter()
        .filter(|r| is_newer(&r.version, current) && !is_newer(&r.version, &product.version))
        .map(|r| Release {
            notes: r
                .notes
                .iter()
                .filter(|n| n.place == "all" || n.place == slug)
                .cloned()
                .collect(),
            ..r.clone()
        })
        .collect();
    Some(UpdateInfo {
        slug: slug.to_owned(),
        name: product.name.clone(),
        current: current.to_owned(),
        version: product.version.clone(),
        releases,
        page: product.page.clone(),
        sums: product.sums.clone(),
        asset: product.downloads.get(os).cloned(),
    })
}

pub fn parse_feed(text: &str) -> Result<Feed, String> {
    serde_json::from_str(text).map_err(|e| format!("The update feed could not be read: {e}"))
}

/// Read the update feed. `DAEDALUS_UPDATE_FEED=<file>` reads a local feed
/// instead (to try a feed before publishing it; installing still downloads
/// over HTTPS).
pub fn fetch_feed() -> Result<Feed, String> {
    let text = match std::env::var_os("DAEDALUS_UPDATE_FEED") {
        Some(file) => std::fs::read_to_string(&file)
            .map_err(|e| format!("{}: {e}", Path::new(&file).display()))?,
        None => fetch_text(FEED_URL)?,
    };
    parse_feed(&text)
}

/// Download the feed and look for an update of `slug`.
pub fn check(slug: &str, current: &str, channel: &str) -> Result<Option<UpdateInfo>, String> {
    let feed = fetch_feed()?;
    Ok(evaluate(
        &feed,
        slug,
        current,
        current_os(),
        effective_channel(channel, current),
    ))
}

/// This edition's product slug and version.
pub fn this_product() -> (&'static str, &'static str) {
    let slug = crate::edition::current().map_or("all", |e| e.slug);
    (slug, env!("CARGO_PKG_VERSION"))
}

/// How an update can be installed for the running program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallPlan {
    /// Linux: copy the tarball's `bin/` and `share/` over this prefix.
    Prefix(PathBuf),
    /// Windows: run the installer (it closes the IDE and replaces it).
    Installer,
    /// macOS: open the disk image for the user to drag the app.
    DiskImage,
    /// Not installable from here; the reason (open the download page).
    Manual(String),
}

/// Where `exe` (the running program) can be updated in place.
pub fn plan_for(exe: &Path, os: &str) -> InstallPlan {
    let s = exe.to_string_lossy();
    if s.contains("/target/") || s.contains("\\target\\") {
        return InstallPlan::Manual(
            "This is a development build (it runs from a cargo target folder).".into(),
        );
    }
    match os {
        "windows" => InstallPlan::Installer,
        "macos" => InstallPlan::DiskImage,
        _ => {
            let Some(prefix) = exe.parent().and_then(Path::parent) else {
                return InstallPlan::Manual("Cannot tell where Daedalus is installed.".into());
            };
            if exe
                .parent()
                .and_then(Path::file_name)
                .is_none_or(|n| n != "bin")
            {
                return InstallPlan::Manual(format!(
                    "Daedalus is not in a bin folder ({}).",
                    exe.display()
                ));
            }
            if !writable(prefix) {
                return InstallPlan::Manual(format!(
                    "{} is a system folder (installed from a package); update it with your package manager.",
                    prefix.display()
                ));
            }
            InstallPlan::Prefix(prefix.to_path_buf())
        }
    }
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".daedalus-write-test-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Download, verify and install `info`. Returns what happened, for the
/// dialog ("Restart to use 4.1.0", "The installer is running", …).
pub fn install(info: &UpdateInfo, work: &Path, progress: &dyn Fn(&str)) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let plan = plan_for(&exe, current_os());
    if let InstallPlan::Manual(why) = &plan {
        return Err(format!(
            "{why} Download {} from {}.",
            info.version, info.page
        ));
    }
    let file = download_verified(info, work, progress)?;
    match plan {
        InstallPlan::Prefix(prefix) => {
            progress(&format!("Installing into {}…", prefix.display()));
            unpack_into(&file, &prefix, work)?;
            let _ = std::fs::remove_dir_all(work);
            Ok(format!(
                "{} {} is installed. Restart to use it.",
                info.name, info.version
            ))
        }
        InstallPlan::Installer => {
            progress("Starting the installer…");
            Command::new(&file)
                .args(["/SILENT", "/NORESTART", "/CLOSEAPPLICATIONS"])
                .stdin(Stdio::null())
                .spawn()
                .map_err(|e| format!("Cannot start the installer: {e}"))?;
            Ok(format!(
                "The {} installer is running; it closes {} and starts it again.",
                info.version, info.name
            ))
        }
        InstallPlan::DiskImage => {
            run(Command::new("open").arg(&file))?;
            Ok(format!(
                "The disk image is open: drag {} to Applications, then restart it.",
                info.name
            ))
        }
        InstallPlan::Manual(why) => Err(why),
    }
}

/// Download this OS's file of `info` into `work` and check its SHA-256
/// against the release's `SHA256SUMS.txt`. Returns the verified file.
pub fn download_verified(
    info: &UpdateInfo,
    work: &Path,
    progress: &dyn Fn(&str),
) -> Result<PathBuf, String> {
    let asset = info.asset.as_ref().ok_or_else(|| {
        format!(
            "{} {} has no download for this system yet.",
            info.name, info.version
        )
    })?;
    if asset.file.contains(['/', '\\']) || asset.file.starts_with('.') {
        return Err(format!("Refusing a suspicious file name: {}", asset.file));
    }
    progress("Reading checksums…");
    let sums = fetch_text(&info.sums)?;
    let sha = checksum_for(&sums, &asset.file).ok_or_else(|| {
        format!(
            "{} is not listed in SHA256SUMS.txt; not installing.",
            asset.file
        )
    })?;
    std::fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
    let file = work.join(&asset.file);
    crate::toolchains::download(&asset.url, &file, &sha, progress)?;
    Ok(file)
}

/// Unpack a Linux release tarball (`<name>/bin`, `<name>/share`) over
/// `prefix`. Returns the files written, relative to `prefix`, so they can
/// be removed again.
pub fn unpack_into(tarball: &Path, prefix: &Path, work: &Path) -> Result<Vec<PathBuf>, String> {
    let unpacked = work.join("unpacked");
    let _ = std::fs::remove_dir_all(&unpacked);
    std::fs::create_dir_all(&unpacked).map_err(|e| e.to_string())?;
    run(Command::new("tar")
        .arg("-xzf")
        .arg(tarball)
        .arg("-C")
        .arg(&unpacked))?;
    let top = single_dir(&unpacked).unwrap_or(unpacked.clone());
    let mut written = Vec::new();
    let tree = ["bin", "share"].iter().any(|sub| top.join(sub).is_dir());
    if tree {
        for sub in ["bin", "share"] {
            let from = top.join(sub);
            if from.is_dir() {
                replace_tree(&from, &prefix.join(sub), &mut written)?;
            }
        }
    } else {
        // A flat archive (Daedalus Pad): the program next to its licence
        // and README. The program files go into `bin/`.
        let docs = top.join(".docs-not-installed");
        std::fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
        for entry in std::fs::read_dir(&top)
            .map_err(|e| e.to_string())?
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().to_ascii_uppercase();
            if name.starts_with("LICENSE") || name.starts_with("README") {
                let _ = std::fs::rename(entry.path(), docs.join(entry.file_name()));
            }
        }
        let _ = std::fs::remove_dir_all(&docs);
        replace_tree(&top, &prefix.join("bin"), &mut written)?;
    }
    let _ = std::fs::remove_dir_all(&unpacked);
    Ok(written
        .into_iter()
        .filter_map(|p| p.strip_prefix(prefix).ok().map(Path::to_path_buf))
        .collect())
}

/// The SHA-256 of `file` in a `sha256sum` listing (`<hex>  <name>` or `<hex> *<name>`).
pub fn checksum_for(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let hex = it.next()?;
        let name = it.next()?.trim_start_matches('*');
        (name == file && hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hex.to_ascii_lowercase())
    })
}

fn single_dir(dir: &Path) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    match entries.as_slice() {
        [one] if one.is_dir() => Some(one.clone()),
        _ => None,
    }
}

/// Copy every file under `from` into `to`. Each file is written next to its
/// target and renamed over it, so a running program (the IDE itself) is
/// replaced instead of failing with "Text file busy".
fn replace_tree(from: &Path, to: &Path, written: &mut Vec<PathBuf>) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let src = entry.path();
        let dst = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            replace_tree(&src, &dst, written)?;
        } else {
            let tmp = to.join(format!(
                ".{}.daedalus-new",
                entry.file_name().to_string_lossy()
            ));
            std::fs::copy(&src, &tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
            std::fs::rename(&tmp, &dst).map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                format!("{}: {e}", dst.display())
            })?;
            written.push(dst);
        }
    }
    Ok(())
}

fn fetch_text(url: &str) -> Result<String, String> {
    let out = crate::lsp::tool_command("curl")
        .args([
            "--proto",
            "=https",
            "--tlsv1.2",
            "-fsSL",
            "--max-time",
            "20",
        ])
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("curl not found ({e}); install curl to check for updates."))?;
    if !out.status.success() {
        return Err(format!(
            "Could not reach {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{:?}: {e}", cmd.get_program()))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{:?} failed: {}",
            cmd.get_program(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

// ------------------------------------------------------------ standalone apps

/// Where an [`AutoUpdate`] is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    /// Not checked (turned off, or checked less than a day ago).
    Idle,
    Checking,
    UpToDate,
    Available(Box<UpdateInfo>),
    /// Downloading or installing; the latest progress line.
    Installing(String),
    /// Installed: restart to use it (or the installer took over).
    Installed(String),
    Failed(String),
}

/// How often the startup check runs.
pub const CHECK_EVERY_SECS: u64 = 24 * 60 * 60;

/// Automatic updates for the apps outside the IDE shell (Pad, Workspace,
/// API, Diff): one background check a day at startup (when allowed), an
/// install on the user's click, then a restart. The IDEs and HUB keep their
/// own command-driven flow; both read the same feed and install the same way.
pub struct AutoUpdate {
    slug: &'static str,
    version: &'static str,
    channel: String,
    cache: PathBuf,
    /// Its presence turns the startup check off (Help › Check for Updates
    /// Automatically).
    off_flag: Option<PathBuf>,
    state: UpdateState,
    dismissed: bool,
    /// The user asked (Help › Check for Updates…): show "up to date" and
    /// errors too.
    manual: bool,
    rx: Option<std::sync::mpsc::Receiver<UpdateState>>,
    repaint: std::sync::Arc<dyn Fn() + Send + Sync>,
}

impl AutoUpdate {
    /// `cache`: the app's cache folder (the download and the daily stamp go
    /// there). With `enabled` false (or `DAEDALUS_NO_UPDATE_CHECK` set) it
    /// stays idle until [`check_now`](Self::check_now).
    pub fn start(
        slug: &'static str,
        version: &'static str,
        channel: &str,
        cache: PathBuf,
        enabled: bool,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let mut me = Self {
            slug,
            version,
            channel: channel.to_owned(),
            cache,
            off_flag: None,
            state: UpdateState::Idle,
            dismissed: false,
            manual: false,
            rx: None,
            repaint: std::sync::Arc::new(repaint),
        };
        let off = std::env::var_os("DAEDALUS_NO_UPDATE_CHECK").is_some();
        if enabled && !off && me.due(now_secs()) {
            me.check(false);
        }
        me
    }

    /// An app's updater: its `Dirs` give the cache and the on/off setting;
    /// the channel follows the running version (an alpha build follows
    /// Alpha). Checks at startup unless the user turned that off.
    pub fn for_app(
        slug: &'static str,
        version: &'static str,
        dirs: &crate::edition::Dirs,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let flag = dirs.config.join("no-update-check");
        let enabled = !flag.exists();
        let mut me = Self::start(
            slug,
            version,
            channel_of(version),
            dirs.cache.clone(),
            enabled,
            repaint,
        );
        me.off_flag = Some(flag);
        me
    }

    /// The startup check is on.
    pub fn auto(&self) -> bool {
        self.off_flag.as_ref().is_none_or(|f| !f.exists())
    }

    /// Turn the startup check on or off (remembered across runs).
    pub fn set_auto(&mut self, on: bool) {
        let Some(flag) = &self.off_flag else {
            return;
        };
        if on {
            let _ = std::fs::remove_file(flag);
        } else {
            if let Some(dir) = flag.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(flag, "");
        }
    }

    fn stamp(&self) -> PathBuf {
        self.cache.join("update-check")
    }

    /// The last check was more than a day ago (or never).
    fn due(&self, now: u64) -> bool {
        std::fs::read_to_string(self.stamp())
            .ok()
            .and_then(|t| t.trim().parse::<u64>().ok())
            .is_none_or(|last| now.saturating_sub(last) >= CHECK_EVERY_SECS)
    }

    /// Check the feed now, in the background (the user asked: the bar also
    /// reports "up to date" and errors).
    pub fn check_now(&mut self) {
        self.check(true);
    }

    fn check(&mut self, manual: bool) {
        if matches!(
            self.state,
            UpdateState::Checking | UpdateState::Installing(_)
        ) {
            return;
        }
        self.dismissed = false;
        self.manual = manual;
        let _ = std::fs::create_dir_all(&self.cache);
        let _ = std::fs::write(self.stamp(), now_secs().to_string());
        let (slug, version, channel) = (self.slug, self.version, self.channel.clone());
        self.spawn(UpdateState::Checking, move |send| {
            send(match check(slug, version, &channel) {
                Ok(Some(info)) => UpdateState::Available(Box::new(info)),
                Ok(None) => UpdateState::UpToDate,
                Err(e) => UpdateState::Failed(e),
            });
        });
    }

    /// Download, verify and install the available update (the user clicked
    /// Update).
    pub fn install(&mut self) {
        let UpdateState::Available(info) = &self.state else {
            return;
        };
        let info = (**info).clone();
        let work = self.cache.join("update").join(&info.version);
        self.spawn(
            UpdateState::Installing("Downloading…".into()),
            move |send| {
                let progress = |line: &str| send(UpdateState::Installing(line.to_owned()));
                send(match install(&info, &work, &progress) {
                    Ok(done) => UpdateState::Installed(done),
                    Err(e) => UpdateState::Failed(e),
                });
            },
        );
    }

    fn spawn(
        &mut self,
        first: UpdateState,
        job: impl FnOnce(&dyn Fn(UpdateState)) + Send + 'static,
    ) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.state = first;
        self.rx = Some(rx);
        let repaint = self.repaint.clone();
        let started = std::thread::Builder::new()
            .name(format!("{}-update", self.slug))
            .spawn(move || {
                job(&|s| {
                    let _ = tx.send(s);
                    repaint();
                })
            });
        if let Err(e) = started {
            self.state = UpdateState::Failed(e.to_string());
            self.rx = None;
        }
    }

    /// Take in news from the background job; call once a frame.
    pub fn poll(&mut self) -> &UpdateState {
        if let Some(rx) = &self.rx {
            while let Ok(s) = rx.try_recv() {
                self.state = s;
            }
        }
        &self.state
    }

    pub fn state(&self) -> &UpdateState {
        &self.state
    }

    /// Something worth a bar at the top of the window.
    pub fn should_show(&self) -> bool {
        !self.dismissed
            && match self.state {
                UpdateState::Available(_)
                | UpdateState::Installing(_)
                | UpdateState::Installed(_) => true,
                UpdateState::Checking | UpdateState::UpToDate | UpdateState::Failed(_) => {
                    self.manual
                }
                UpdateState::Idle => false,
            }
    }

    /// Hide the bar until the next check.
    pub fn dismiss(&mut self) {
        self.dismissed = true;
    }

    /// Start the installed version (same arguments) and return; the caller
    /// then closes its window.
    pub fn restart(&self) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Command::new(exe)
            .args(std::env::args_os().skip(1))
            .stdin(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Cannot restart: {e}"))
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_update_checks_at_most_once_a_day() {
        let dir = std::env::temp_dir().join(format!("daedalus-auto-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Disabled: stays idle and writes no stamp.
        let up = AutoUpdate::start("pad", "1.0.0", "stable", dir.clone(), false, || {});
        assert_eq!(up.state(), &UpdateState::Idle);
        assert!(up.due(1_000_000));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(up.stamp(), "1000000").unwrap();
        assert!(!up.due(1_000_000 + CHECK_EVERY_SECS - 1));
        assert!(up.due(1_000_000 + CHECK_EVERY_SECS));
        std::fs::write(up.stamp(), "garbage").unwrap();
        assert!(up.due(0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auto_update_bar_follows_state_and_dismiss() {
        let mut up =
            AutoUpdate::start("pad", "1.0.0", "stable", std::env::temp_dir(), false, || {});
        assert!(!up.should_show());
        let feed = parse_feed(FEED).unwrap();
        let info = evaluate(&feed, "rust", "4.0.0", "linux", "stable").unwrap();
        up.state = UpdateState::Available(Box::new(info));
        assert!(up.should_show());
        up.dismiss();
        assert!(!up.should_show());
        // Install from a non-available state does nothing.
        up.state = UpdateState::UpToDate;
        up.install();
        assert_eq!(up.state(), &UpdateState::UpToDate);
        // "Up to date" and errors show only after a manual check.
        up.dismissed = false;
        assert!(!up.should_show());
        up.manual = true;
        assert!(up.should_show());
    }

    const FEED: &str = r#"{
      "schema": 1, "latest": "4.1.0",
      "products": {
        "rust": {"name": "Daedalus Rust", "repo": "DaedalusRust", "version": "4.1.0",
                 "page": "https://x/ides/rust/", "sums": "https://x/SHA256SUMS.txt",
                 "downloads": {"linux": {"url": "https://x/a.tar.gz", "file": "a.tar.gz"}}}
      },
      "releases": [
        {"version": "4.1.0", "date": "2026-12-05", "title": "Input", "summary": "s",
         "notes": [{"kind": "fixed", "where": "all", "text": "stdin"},
                   {"kind": "new", "where": "web", "text": "web only"},
                   {"kind": "new", "where": "rust", "text": "rust only"}]},
        {"version": "4.0.0", "date": "2026-12-04", "title": "Plugins", "summary": "s", "notes": []}
      ]
    }"#;

    #[test]
    fn versions_compare() {
        assert!(is_newer("4.1.0", "4.0.0"));
        assert!(is_newer("v10.0", "9.9.9"));
        assert!(!is_newer("4.0.0", "4.0.0"));
        assert!(!is_newer("next", "4.0.0"));
        assert_eq!(parse_version("4.1.0-beta.1"), Some((4, 1, 0)));
        // Pre-releases: before their release, after the previous one.
        assert!(is_newer("5.0.0", "5.0.0-alpha.1"));
        assert!(!is_newer("5.0.0-alpha.1", "5.0.0"));
        assert!(is_newer("5.0.0-alpha.1", "4.3.1"));
        assert!(!is_newer("4.3.1", "5.0.0-alpha.1"));
        assert!(is_newer("5.0.0-alpha.10", "5.0.0-alpha.2"));
        assert!(is_newer("5.0.0-beta.1", "5.0.0-alpha.10"));
        assert!(!is_newer("5.0.0-alpha.1", "5.0.0-alpha.1"));
    }

    #[test]
    fn finds_the_update_and_its_notes() {
        let feed = parse_feed(FEED).unwrap();
        let u = evaluate(&feed, "rust", "4.0.0", "linux", "stable").unwrap();
        assert_eq!(u.version, "4.1.0");
        assert_eq!(u.releases.len(), 1);
        let texts: Vec<_> = u.releases[0]
            .notes
            .iter()
            .map(|n| n.text.as_str())
            .collect();
        assert_eq!(texts, ["stdin", "rust only"]);
        assert_eq!(u.asset.unwrap().file, "a.tar.gz");
        assert!(evaluate(&feed, "rust", "4.1.0", "linux", "stable").is_none());
        assert!(evaluate(&feed, "go", "4.0.0", "linux", "stable").is_none());
        assert!(
            evaluate(&feed, "rust", "4.0.0", "windows", "stable")
                .unwrap()
                .asset
                .is_none()
        );
    }

    #[test]
    fn channels_offer_prereleases_only_to_those_who_ask() {
        let mut feed = parse_feed(FEED).unwrap();
        let beta = |v: &str| Product {
            version: v.into(),
            ..feed.products["rust"].clone()
        };
        let betas = BTreeMap::from([("rust".to_owned(), beta("5.0.0-beta.2"))]);
        let alphas = BTreeMap::from([("rust".to_owned(), beta("5.0.0-alpha.9"))]);
        feed.channels.insert("beta".into(), betas);
        feed.channels.insert("alpha".into(), alphas);
        fn offered(feed: &Feed, cur: &str, ch: &str) -> Option<String> {
            evaluate(feed, "rust", cur, "linux", ch).map(|u| u.version)
        }
        // Stable never sees a prerelease.
        assert_eq!(offered(&feed, "4.0.0", "stable").as_deref(), Some("4.1.0"));
        // Beta takes the newest of beta and stable; alpha of all three.
        assert_eq!(
            offered(&feed, "4.0.0", "beta").as_deref(),
            Some("5.0.0-beta.2")
        );
        assert_eq!(
            offered(&feed, "4.0.0", "alpha").as_deref(),
            Some("5.0.0-beta.2")
        );
        assert_eq!(offered(&feed, "5.0.0-beta.2", "beta"), None);
        // A beta install is never offered an older stable (no downgrade).
        assert_eq!(offered(&feed, "5.0.0-beta.1", "stable"), None);
        // Once 5.0.0 is stable, beta users get it.
        feed.products.get_mut("rust").unwrap().version = "5.0.0".into();
        assert_eq!(
            offered(&feed, "5.0.0-beta.2", "beta").as_deref(),
            Some("5.0.0")
        );
    }

    #[test]
    fn channel_follows_the_running_version_until_chosen() {
        assert_eq!(channel_of("4.3.1"), "stable");
        assert_eq!(channel_of("5.0.0-beta.1"), "beta");
        assert_eq!(channel_of("5.0.0-rc.1"), "beta");
        assert_eq!(channel_of("5.0.0-alpha.2"), "alpha");
        assert_eq!(effective_channel("", "5.0.0-beta.2"), "beta");
        assert_eq!(effective_channel("", "4.3.1"), "stable");
        assert_eq!(effective_channel("stable", "5.0.0-beta.2"), "stable");
        // A feed with `channels` still reads (older clients ignore it).
        let mut v: serde_json::Value = serde_json::from_str(FEED).unwrap();
        v["channels"] = serde_json::json!({"beta": {}});
        assert!(parse_feed(&v.to_string()).is_ok());
    }

    #[test]
    fn newer_schema_is_ignored() {
        let mut feed = parse_feed(FEED).unwrap();
        feed.schema = 99;
        assert!(evaluate(&feed, "rust", "4.0.0", "linux", "stable").is_none());
    }

    #[test]
    fn checksums_are_matched_by_file_name() {
        let h = "a".repeat(64);
        let sums = format!(
            "{h}  daedalus-rust-4.1.0-linux-x86_64.tar.gz\n{}  other\n",
            "b".repeat(64)
        );
        assert_eq!(
            checksum_for(&sums, "daedalus-rust-4.1.0-linux-x86_64.tar.gz"),
            Some(h)
        );
        assert_eq!(checksum_for(&sums, "missing"), None);
        assert_eq!(checksum_for("zz  f", "f"), None);
    }

    #[test]
    fn install_plan_by_location() {
        assert!(matches!(
            plan_for(
                Path::new("/home/u/src/daedalus/target/debug/daedalus"),
                "linux"
            ),
            InstallPlan::Manual(_)
        ));
        assert_eq!(
            plan_for(Path::new("C:\\Daedalus\\daedalus.exe"), "windows"),
            InstallPlan::Installer
        );
        let tmp = std::env::temp_dir().join(format!("daedalus-plan-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("bin")).unwrap();
        assert_eq!(
            plan_for(&tmp.join("bin/daedalus-rust"), "linux"),
            InstallPlan::Prefix(tmp.clone())
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    #[cfg(unix)]
    fn replace_tree_swaps_a_busy_file() {
        let root = std::env::temp_dir().join(format!("daedalus-replace-{}", std::process::id()));
        let (from, to) = (root.join("new/bin"), root.join("old/bin"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("tool"), b"v2").unwrap();
        std::fs::write(to.join("tool"), b"v1").unwrap();
        // An open handle on the old file (like a running binary) keeps working.
        let held = std::fs::File::open(to.join("tool")).unwrap();
        let mut written = Vec::new();
        replace_tree(&from, &to, &mut written).unwrap();
        assert_eq!(std::fs::read(to.join("tool")).unwrap(), b"v2");
        assert_eq!(written, vec![to.join("tool")]);
        drop(held);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A release tarball unpacks over a prefix and reports what it wrote,
    /// so Daedalus HUB can remove exactly those files again.
    #[test]
    #[cfg(unix)]
    fn unpack_into_lists_the_files_it_wrote() {
        let root = std::env::temp_dir().join(format!("daedalus-unpack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let pkg = root.join("src/daedalus-go-1.0.0-linux-x86_64");
        std::fs::create_dir_all(pkg.join("bin")).unwrap();
        std::fs::create_dir_all(pkg.join("share/icons")).unwrap();
        std::fs::write(pkg.join("bin/daedalus-go"), b"ide").unwrap();
        std::fs::write(pkg.join("share/icons/go.png"), b"png").unwrap();
        let tarball = root.join("go.tar.gz");
        run(Command::new("tar")
            .arg("-czf")
            .arg(&tarball)
            .arg("-C")
            .arg(root.join("src"))
            .arg("daedalus-go-1.0.0-linux-x86_64"))
        .unwrap();
        let prefix = root.join("prefix");
        let mut files = unpack_into(&tarball, &prefix, &root.join("work")).unwrap();
        files.sort();
        assert_eq!(
            files,
            vec![
                PathBuf::from("bin/daedalus-go"),
                PathBuf::from("share/icons/go.png")
            ]
        );
        assert_eq!(
            std::fs::read(prefix.join("bin/daedalus-go")).unwrap(),
            b"ide"
        );

        // Flat (Daedalus Pad): the program goes into bin/, the licence stays out.
        let flat = root.join("flat");
        std::fs::create_dir_all(&flat).unwrap();
        std::fs::write(flat.join("daedalus-pad"), b"pad").unwrap();
        std::fs::write(flat.join("LICENSE-MIT"), b"mit").unwrap();
        let pad = root.join("pad.tar.gz");
        run(Command::new("tar")
            .arg("-czf")
            .arg(&pad)
            .arg("-C")
            .arg(&flat)
            .arg("."))
        .unwrap();
        let files = unpack_into(&pad, &prefix, &root.join("work")).unwrap();
        assert_eq!(files, vec![PathBuf::from("bin/daedalus-pad")]);
        assert!(!prefix.join("bin/LICENSE-MIT").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}

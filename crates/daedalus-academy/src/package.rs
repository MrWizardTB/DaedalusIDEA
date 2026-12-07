//! `.dacademy` packages: a zip of a course folder. Import checks every
//! entry name (no `..`, no absolute paths), the entry count and the
//! unpacked size before anything is written, then parses the course.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::course::{Course, Files, safe_rel};

/// Largest course unpacked, and most entries, a package may hold.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 10_000;

/// Write `files` (a parsed-valid course) as a `.dacademy` zip at `out`.
pub fn export(files: &Files, out: &Path) -> Result<(), String> {
    Course::parse(files)?;
    let tmp = out.with_extension("dacademy.part");
    let file = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    let mut write = || -> zip::result::ZipResult<()> {
        for (path, bytes) in files {
            zip.start_file(path.as_str(), opts)?;
            zip.write_all(bytes)?;
        }
        Ok(())
    };
    let result = write().and_then(|()| zip.finish().map(drop));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("writing {}: {e}", out.display()));
    }
    std::fs::rename(&tmp, out).map_err(|e| format!("{}: {e}", out.display()))
}

/// Read a `.dacademy` package into memory and check it is a valid course.
pub fn read(path: &Path) -> Result<(Course, Files), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| format!("{}: not a .dacademy package ({e})", path.display()))?;
    if zip.len() > MAX_ENTRIES {
        return Err(format!("package has more than {MAX_ENTRIES} files"));
    }
    let mut files = Files::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|e| format!("package entry name: {e}"))?
            .trim_start_matches("./")
            .to_owned();
        if !safe_rel(&name) || entry.enclosed_name().is_none() {
            return Err(format!("package entry with an unsafe path: {name}"));
        }
        if entry.is_symlink() {
            return Err(format!("package entry is a link: {name}"));
        }
        total = total.saturating_add(entry.size());
        if total > MAX_BYTES {
            return Err(format!(
                "package unpacks to more than {} MB",
                MAX_BYTES / 1024 / 1024
            ));
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        // Bounded even if the header lies about the size.
        (&mut entry)
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{name}: {e}"))?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(format!("{name} is too large"));
        }
        files.insert(name, bytes);
    }
    let course = Course::parse(&files)?;
    Ok((course, files))
}

/// Write a course's files under `root/<course id>/`, replacing an older copy.
pub fn install(course: &Course, files: &Files, root: &Path) -> Result<PathBuf, String> {
    let dest = root.join(&course.id);
    let tmp = root.join(format!(".{}.installing", course.id));
    let _ = std::fs::remove_dir_all(&tmp);
    for (rel, bytes) in files {
        if !safe_rel(rel) {
            return Err(format!("unsafe path: {rel}"));
        }
        let path = tmp.join(rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&tmp, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::tests::sample;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("academy-pkg-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn export_read_install_round_trip() {
        let dir = tmp("rt");
        let pkg = dir.join("demo.dacademy");
        export(&sample(), &pkg).unwrap();
        let (course, files) = read(&pkg).unwrap();
        assert_eq!(course.id, "demo");
        assert_eq!(files, sample());
        let at = install(&course, &files, &dir.join("courses")).unwrap();
        assert!(at.join("stages/one/files/main.py").is_file());
        // Installing again replaces the copy.
        install(&course, &files, &dir.join("courses")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_unsafe_entries() {
        let dir = tmp("evil");
        let pkg = dir.join("evil.dacademy");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&pkg).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (p, t) in &sample() {
            zip.start_file(p.as_str(), opts).unwrap();
            zip.write_all(t).unwrap();
        }
        zip.start_file("../../escape.txt", opts).unwrap();
        zip.write_all(b"x").unwrap();
        zip.finish().unwrap();
        assert!(read(&pkg).unwrap_err().contains("unsafe path"));
        assert!(!dir.parent().unwrap().join("escape.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_refuses_an_invalid_course() {
        let dir = tmp("bad");
        let mut f = sample();
        f.remove("course.toml");
        assert!(export(&f, &dir.join("x.dacademy")).is_err());
        assert!(!dir.join("x.dacademy").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

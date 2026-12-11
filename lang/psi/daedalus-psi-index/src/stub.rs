//! Stubs: the declarations of one file, enough to search and navigate
//! without parsing it again.

use daedalus_psi_core::{PsiFile, PsiKind, TextRange};

/// One declaration of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stub {
    pub name: String,
    pub kind: PsiKind,
    /// The whole declaration (bytes).
    pub range: TextRange,
    /// Just the name (bytes).
    pub name_range: TextRange,
    /// Zero-based line of the name.
    pub line: u32,
    /// Name of the enclosing class / struct / impl / module, if any.
    pub container: Option<String>,
}

/// How a file looked when its stubs were taken: changed mtime or length
/// means "maybe changed", then the content hash decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileStamp {
    /// Modification time in nanoseconds since the Unix epoch (0 = unknown).
    pub mtime_ns: i64,
    pub len: u64,
    /// [`content_hash`] of the text.
    pub hash: u64,
}

impl FileStamp {
    pub fn of_text(text: &str, mtime_ns: i64) -> Self {
        Self {
            mtime_ns,
            len: text.len() as u64,
            hash: content_hash(text.as_bytes()),
        }
    }

    /// Same mtime and length: no need to read the file again.
    pub fn same_metadata(&self, other: &FileStamp) -> bool {
        self.mtime_ns == other.mtime_ns && self.len == other.len
    }
}

/// FNV-1a 64 of `bytes`: stable across builds and Rust versions (it is
/// persisted), not cryptographic.
pub fn content_hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The stubs of a parsed file: [`PsiFile::symbols`] with container names.
pub fn stubs_of(file: &PsiFile) -> Vec<Stub> {
    file.symbols()
        .into_iter()
        .map(|s| Stub {
            line: file.line_of(s.name_range.start) as u32,
            container: s.container.and_then(|c| file.name(c)).map(str::to_owned),
            name: s.name,
            kind: s.kind,
            range: s.range,
            name_range: s.name_range,
        })
        .collect()
}

/// Stubs and stamp of one indexed file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileStubs {
    /// Language display name (`"Rust"`).
    pub language: String,
    pub stamp: FileStamp,
    pub stubs: Vec<Stub>,
}

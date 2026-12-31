//! A running macOS app and the executable at its path can diverge after installation.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(PartialEq, Eq)]
struct Identity {
    device: u64,
    inode: u64,
    modified: Option<SystemTime>,
}

impl From<Metadata> for Identity {
    fn from(file: Metadata) -> Self {
        Self { device: file.dev(), inode: file.ino(), modified: file.modified().ok() }
    }
}

pub(super) struct Executable {
    path: PathBuf,
    started_as: Identity,
}

impl Executable {
    pub(super) fn current() -> Option<Self> {
        Self::at(std::env::current_exe().ok()?)
    }

    fn at(path: PathBuf) -> Option<Self> {
        let started_as = path.metadata().ok()?.into();
        Some(Self { path, started_as })
    }

    pub(super) fn replaced(&self) -> bool {
        self.path.metadata().is_ok_and(|file| Identity::from(file) != self.started_as)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_an_executable_at_the_same_path_is_detected() {
        let dir = std::env::temp_dir().join(format!("kadrell-replaced-app-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("Kadrell");
        std::fs::write(&path, "running").unwrap();
        let original = Executable::at(path.clone()).unwrap();
        assert!(!original.replaced());
        let replacement = dir.join("new");
        std::fs::write(&replacement, "updated").unwrap();
        std::fs::rename(replacement, &path).unwrap();
        assert!(original.replaced());
        assert!(!Executable::at(path).unwrap().replaced());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

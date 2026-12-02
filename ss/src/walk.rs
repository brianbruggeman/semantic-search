use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

use globset::Glob;
use thiserror::Error;

use ignore::WalkBuilder;
use proxima::pipe::Pipe;

use crate::error::IndexError;

/// source: `() -> Vec<PathBuf>`; gitignore-aware listing of regular files under `root`.
#[derive(Debug, Clone)]
pub struct Walk {
    root: PathBuf,
}

impl Walk {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }
}

impl Pipe for Walk {
    type In = ();
    type Out = Vec<PathBuf>;
    type Err = IndexError;

    fn call(&self, _input: Self::In) -> impl Future<Output = Result<Self::Out, Self::Err>> {
        let root = self.root.clone();
        async move {
            tokio::task::spawn_blocking(move || Ok(list_files(&root)))
                .await
                .map_err(|error| IndexError::Join(error.to_string()))?
        }
    }
}

/// Files honoring `.gitignore`, `.ignore` and global excludes even outside a git work tree; hidden entries skipped.
#[must_use]
pub fn list_files(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = WalkBuilder::new(root)
        .require_git(false)
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .map(ignore::DirEntry::into_path)
        .collect();
    files.sort();
    files
}

/// Default budget for numbered and unnumbered path lists, in tokens.
pub const PATHS_BUDGET: usize = 500;

#[derive(Debug, Error)]
pub enum PathListError {
    #[error("{path}: {source}")]
    Directory { path: PathBuf, source: io::Error },
    #[error("invalid filename glob: {0}")]
    Pattern(#[from] globset::Error),
}

/// Sorted immediate names, with a trailing slash on directories. Symlinks
/// are displayed as entries and never followed.
///
/// # Errors
/// Returns an error if the directory or one of its entries cannot be read.
pub fn list_directory(root: &Path) -> Result<Vec<String>, PathListError> {
    let error = |source| PathListError::Directory { path: root.to_path_buf(), source };
    let mut entries = std::fs::read_dir(root)
        .map_err(error)?
        .map(|entry| {
            let entry = entry.map_err(error)?;
            let mut name = escaped_path(Path::new(&entry.file_name()));
            if entry.file_type().map_err(error)?.is_dir() {
                name.push('/');
            }
            Ok(name)
        })
        .collect::<Result<Vec<_>, PathListError>>()?;
    entries.sort();
    Ok(entries)
}

/// Sorted paths of ignore-aware, regular files whose basename matches a glob.
///
/// # Errors
/// Returns an error if the root is unreadable or the pattern is invalid.
pub fn find_names(root: &Path, pattern: &str) -> Result<Vec<String>, PathListError> {
    let _directory = std::fs::read_dir(root).map_err(|source| PathListError::Directory { path: root.to_path_buf(), source })?;
    let glob = Glob::new(pattern)?.compile_matcher();
    Ok(list_files(root)
        .into_iter()
        .filter(|file| file.file_name().is_some_and(|name| glob.is_match(Path::new(name))))
        .filter_map(|file| file.strip_prefix(root).ok().map(escaped_path))
        .collect())
}

fn escaped_path(path: &Path) -> String {
    let mut escaped = String::new();
    for ch in path.to_string_lossy().chars() {
        if ch.is_control() || ch == '\\' {
            escaped.extend(ch.escape_default());
        } else {
            escaped.push(ch);
        }
    }
    escaped
}

/// Render one path per line within the byte budget, keeping complete paths.
#[must_use]
pub fn path_list_text(paths: &[String], budget: usize) -> String {
    let limit = budget.saturating_mul(4);
    let footer_room = format!("cut: {} more paths\n", paths.len()).len();
    let mut out = String::new();
    let mut cut = None;
    for (index, path) in paths.iter().enumerate() {
        let remaining = limit - out.len();
        if remaining >= footer_room {
            cut = Some((out.len(), index));
        }
        if path.len() >= remaining {
            if let Some((offset, first_omitted)) = cut {
                out.truncate(offset);
                let _ = writeln!(out, "cut: {} more paths", paths.len() - first_omitted);
            }
            break;
        }
        let _ = writeln!(out, "{path}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[proxima::test(runtime = "tokio")]
    async fn walk_skips_gitignored_hidden_and_keeps_regular_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src")).expect("mkdir");
        std::fs::write(dir.path().join(".gitignore"), "target/\n*.log\n").expect("gitignore");
        std::fs::create_dir_all(dir.path().join("target")).expect("mkdir");
        std::fs::write(dir.path().join("target/out.rs"), "fn x() {}").expect("write");
        std::fs::write(dir.path().join("run.log"), "noise").expect("write");
        std::fs::write(dir.path().join(".hidden"), "secret").expect("write");
        std::fs::write(dir.path().join("src/lib.rs"), "fn y() {}").expect("write");

        let found = Walk::new(dir.path()).call(()).await.expect("walk");

        let names: Vec<String> = found
            .iter()
            .map(|path| {
                path.strip_prefix(dir.path())
                    .expect("under root")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, vec!["src/lib.rs".to_owned()]);
    }
}

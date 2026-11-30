use std::{
    borrow::Borrow,
    ffi::OsStr,
    fmt,
    io,
    ops::{
        Deref,
        Div,
    },
    path::{
        Component,
        Path as StdPath,
        PathBuf,
    },
};

use derive_more::{
    AsRef,
    From,
    Into,
};
use path_absolutize::Absolutize;
use serde::{
    Deserialize,
    Serialize,
};

/// An owned filesystem path.
///
/// Dereferences to [`std::path::Path`]; inherent methods that share a name with a std method
/// shadow it and return an owned [`Path`]. Equality, hashing, and ordering follow [`PathBuf`], not
/// filesystem identity.
///
/// Serde delegates to [`PathBuf`], so serializing a non-UTF-8 path fails. [`fmt::Display`]
/// replaces invalid Unicode with `U+FFFD`.
///
/// The `/` operator joins like [`Path::join`]: an absolute right-hand side replaces the base.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, AsRef, From, Into)]
#[as_ref(StdPath, OsStr, PathBuf)]
#[from(&str, &OsStr, &StdPath, &PathBuf, String, std::ffi::OsString, PathBuf)]
#[serde(transparent)]
pub struct Path(PathBuf);

impl Path {
    /// Copies the path data; use [`Path::from`] to take ownership of an existing buffer.
    pub fn new(path: impl AsRef<StdPath>) -> Self {
        Self(path.as_ref().to_path_buf())
    }

    /// Wraps [`std::path::absolute`], so `..` stays on Unix; use [`Self::absolutize`] to resolve it
    /// lexically.
    pub fn absolute(&self) -> io::Result<Self> {
        std::path::absolute(&self.0).map(Self)
    }

    /// Makes the path absolute against the current working directory and resolves `.` and `..`
    /// lexically, without resolving symlinks or requiring the path to exist. `..` past the root stays
    /// at the root; an empty path resolves to the current working directory.
    ///
    /// Lexical `..` handling can differ from the filesystem when a preceding component is a
    /// symlink; use [`SyncFsOps::canonicalize_sync`](crate::sync_fs_ops::SyncFsOps::canonicalize_sync)
    /// when the path must exist and match the filesystem.
    pub fn absolutize(&self) -> io::Result<Self> {
        #[cfg(all(unix, not(target_os = "cygwin")))]
        if self.0.is_absolute() {
            return Ok(self.normalize_from(StdPath::new("")));
        }

        Ok(Self(self.0.absolutize()?.into_owned()))
    }

    /// Like [`Self::absolutize`], but resolves a relative path against `base` instead of the
    /// current working directory. `base` is used as given: a relative `base` gives a relative
    /// result, and its own `..` components are not resolved.
    #[must_use]
    pub fn absolutize_from(&self, base: impl AsRef<StdPath>) -> Self {
        #[cfg(all(unix, not(target_os = "cygwin")))]
        return self.normalize_from(if self.0.is_absolute() {
            StdPath::new("")
        } else {
            base.as_ref()
        });

        #[cfg(not(all(unix, not(target_os = "cygwin"))))]
        Self(self.0.absolutize_from(base).into_owned())
    }

    #[cfg(all(unix, not(target_os = "cygwin")))]
    fn normalize_from(&self, base: &StdPath) -> Self {
        use std::{
            ffi::OsString,
            os::unix::ffi::{
                OsStrExt,
                OsStringExt,
            },
        };

        let bytes = self.0.as_os_str().as_bytes();
        if bytes.is_empty() {
            return Self::from(base);
        }

        let absolute = bytes.starts_with(b"/");
        // A full reduction lets the compiler check ordinary absolute paths in blocks.
        if absolute
            && !bytes.ends_with(b"/")
            && !bytes.array_windows().fold(false, |found, &[left, right]| {
                found | ((left == b'/') & matches!(right, b'/' | b'.'))
            })
        {
            return Self::from(self.as_path());
        }

        // Only the input's ".." cancels components. A ".." in the base is itself a component.
        let path_parts = bytes
            .rsplit(|&b| b == b'/')
            .filter(|&part| !matches!(part, b"" | b"."))
            .map(|part| (part, part == b".."));

        let base_parts = base
            .iter()
            .rev()
            .map(OsStr::as_bytes)
            .take_while(|&part| part != b"/")
            .map(|part| (part, false));

        let mut parents = 0_usize;
        let parts = path_parts.chain(base_parts).filter_map(move |(part, parent)| {
            if parent {
                parents += 1;
                None
            } else if parents > 0 {
                parents -= 1;
                None
            } else {
                Some(part)
            }
        });

        // Count surviving bytes from the end so even a long path that collapses to "/" needs no stack.
        let size = parts.clone().map(|part| part.len() + 1).sum::<usize>();
        let len = if absolute || base.has_root() {
            size.max(1)
        } else {
            size.saturating_sub(1)
        };

        // Normalization only removes bytes. When the lengths match, the ordinary join is already exact.
        let base_len = base.as_os_str().len();
        if len == base_len + usize::from(base_len != 0) + bytes.len() {
            return join(base, self.as_path());
        }

        let mut out = vec![b'/'; len];
        let mut end = len;
        for part in parts {
            let start = end - part.len();
            out[start..end].copy_from_slice(part);
            end = start.saturating_sub(1);
        }

        Self(OsString::from_vec(out).into())
    }

    pub fn as_path(&self) -> &StdPath {
        &self.0
    }

    #[must_use]
    pub fn join(&self, path: impl AsRef<StdPath>) -> Self {
        join(&self.0, path.as_ref())
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.parent().map(Self::new)
    }

    /// # Panics
    ///
    /// Panics if `extension` contains a path separator, as the std method does.
    #[must_use]
    pub fn with_added_extension<S: AsRef<OsStr>>(&self, extension: S) -> Self {
        Self(self.0.with_added_extension(extension))
    }

    /// # Panics
    ///
    /// Panics if `extension` contains a path separator, as the std method does.
    #[must_use]
    pub fn with_extension<S: AsRef<OsStr>>(&self, extension: S) -> Self {
        Self(self.0.with_extension(extension))
    }

    #[must_use]
    pub fn with_file_name<S: AsRef<OsStr>>(&self, file_name: S) -> Self {
        let mut components = self.0.components();
        let base = match components.next_back() {
            Some(Component::Normal(_)) => components.as_path(),
            _ => self.as_path(),
        };

        join(base, StdPath::new(&file_name))
    }
}

pub(crate) fn join(base: &StdPath, path: &StdPath) -> Path {
    // On Cygwin an absolute path like /tmp can retain the base's drive prefix.
    if base.is_empty() || (!cfg!(target_os = "cygwin") && path.is_absolute()) {
        return Path::from(path);
    }

    if path.has_root() {
        return Path::from(base.join(path));
    }

    let mut joined = PathBuf::with_capacity(base.as_os_str().len() + 1 + path.as_os_str().len());
    base.clone_into(&mut joined);
    joined.push(path);
    Path(joined)
}

impl AsRef<Path> for Path {
    fn as_ref(&self) -> &Path {
        self
    }
}

impl Borrow<StdPath> for Path {
    fn borrow(&self) -> &StdPath {
        &self.0
    }
}

impl Clone for Path {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

impl Deref for Path {
    type Target = StdPath;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0.display(), f)
    }
}

impl<P: AsRef<StdPath>> Div<P> for Path {
    type Output = Path;

    /// Reuses the left-hand buffer.
    fn div(mut self, rhs: P) -> Path {
        self.0.push(rhs);
        self
    }
}

impl<P: AsRef<StdPath>> Div<P> for &Path {
    type Output = Path;

    fn div(self, rhs: P) -> Path {
        self.join(rhs)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{
            BTreeMap,
            HashMap,
        },
        env,
        path::MAIN_SEPARATOR,
    };

    use super::*;
    use crate::path;

    #[test]
    fn absolutize_resolves_dot_components_lexically() -> io::Result<()> {
        let base = if cfg!(windows) { r"C:\base" } else { "/base" };
        let expected = Path::new(base).join("b");

        assert_eq!(path!("a/../b").absolutize_from(base), expected);
        assert_eq!(
            path!("../../b").absolutize_from(base),
            Path::new(base).with_file_name("b")
        );

        assert_eq!(path!("a/../b").absolutize()?, path!(env::current_dir()?) / "b");
        Ok(())
    }

    #[test]
    fn owned_and_borrowed_div_join_without_changing_the_base() {
        let base = path!("base");
        let expected = Path::from(format!("base{MAIN_SEPARATOR}sub"));

        assert_eq!(&base / "sub", expected);
        assert_eq!(base.clone() / path!("sub"), expected);
        assert_eq!(base, path!("base"));
    }

    #[test]
    fn div_with_absolute_operand_replaces_base() {
        let absolute = if cfg!(windows) { r"C:\abs" } else { "/abs" };
        assert_eq!(path!("base") / absolute, path!(absolute));
    }

    #[test]
    fn join_and_with_file_name_preserve_std_path_spelling() {
        for (base, rhs) in [
            ("", "./file"),
            ("a//b/./", ""),
            ("a/..", "file"),
            ("a/file", "/rooted"),
            (r"C:\a\file", r"\rooted"),
            (r"C:\a\file", r"D:relative"),
            (r"\\?\C:\a\file", r"..\b\.\file"),
        ] {
            let path = Path::new(base);
            let base = StdPath::new(base);
            assert_eq!(path.join(rhs).as_os_str(), base.join(rhs).as_os_str());
            assert_eq!(
                path.with_file_name(rhs).as_os_str(),
                base.with_file_name(rhs).as_os_str()
            );
        }
    }

    #[test]
    fn display_honors_width_and_precision() {
        assert_eq!(format!("{:>6}", path!("ab")), "    ab");
        assert_eq!(format!("{:.2}", path!("abcd")), "ab");
    }

    #[test]
    fn std_path_can_look_up_owned_keys_by_component_equality() {
        let key = path!("a/./b/");
        let query = StdPath::new("a//b");

        assert_eq!(HashMap::from([(key.clone(), 1)]).get(query), Some(&1));
        assert_eq!(BTreeMap::from([(key, 1)]).get(query), Some(&1));
    }

    #[test]
    fn absolutize_from_handles_empty_path_and_relative_base() {
        let base = if cfg!(windows) { r"C:\base" } else { "/base" };
        assert_eq!(path!("").absolutize_from(base), path!(base));
        assert_eq!(path!("a/../b").absolutize_from("rel"), path!("rel") / "b");
        assert!(!path!("x").absolutize_from("rel").is_absolute());
    }

    #[cfg(all(unix, not(target_os = "cygwin")))]
    #[test]
    fn absolutize_from_preserves_base_components_and_non_utf8_names() {
        use std::os::unix::ffi::OsStrExt;

        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"", b"//a///b/.", b"//a///b/."),
            (b"x/../../y", b"./a/../b/", b"./a/../y"),
            (b"../../x", b"rel", b"x"),
            (b"//a/../.././\xff//", b"unused", b"/\xff"),
        ];

        for &(path, base, expected) in cases {
            let result = Path::new(OsStr::from_bytes(path)).absolutize_from(OsStr::from_bytes(base));
            assert_eq!(result.as_os_str().as_bytes(), expected);
        }
    }
}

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

/// An owned path with the component-wise equality, hashing, and ordering of [`PathBuf`].
///
/// The `/` operator follows [`Path::join`]. As with [`std::path::Path::with_extension`] and
/// [`std::path::Path::with_added_extension`], a separator in the extension causes a panic.
///
/// Serialization requires UTF-8. [`fmt::Display`] replaces invalid Unicode with `U+FFFD`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, AsRef, From, Into)]
#[as_ref(StdPath, OsStr, PathBuf)]
#[from(&str, &OsStr, &StdPath, &PathBuf, String, std::ffi::OsString, PathBuf)]
#[serde(transparent)]
pub struct Path(PathBuf);

impl Path {
    pub fn new(path: impl AsRef<StdPath>) -> Self {
        Self(path.as_ref().to_path_buf())
    }

    /// Follows [`std::path::absolute`], which preserves `..` on Unix.
    pub fn absolute(&self) -> io::Result<Self> {
        std::path::absolute(&self.0).map(Self)
    }

    /// Resolves `.` and `..` lexically against the current working directory. An empty path yields
    /// the working directory, and `..` at the root stays there.
    ///
    /// This does not access the named path. To resolve symlinks on disk, use
    /// [`SyncFsOps::canonicalize_sync`](crate::sync_fs_ops::SyncFsOps::canonicalize_sync).
    pub fn absolutize(&self) -> io::Result<Self> {
        #[cfg(all(unix, not(target_os = "cygwin")))]
        if self.0.is_absolute() {
            return Ok(self.normalize_from(StdPath::new("")));
        }

        Ok(Self(self.0.absolutize()?.into_owned()))
    }

    /// Like [`Self::absolutize`] with an explicit base. For relative input, a relative base gives
    /// a relative result, and `..` components in the base are taken literally.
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

        let mut components_to_skip = 0_usize;
        let parts = path_parts
            .chain(base_parts)
            .filter_map(move |(part, cancels_preceding)| {
                if cancels_preceding {
                    components_to_skip += 1;
                    None
                } else if components_to_skip > 0 {
                    components_to_skip -= 1;
                    None
                } else {
                    Some(part)
                }
            });

        // Scanning backwards avoids a component stack even when a long path collapses to "/".
        let len_with_separators = parts.clone().map(|part| part.len() + 1).sum::<usize>();
        let len = if absolute || base.has_root() {
            len_with_separators.max(1)
        } else {
            len_with_separators.saturating_sub(1)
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

    #[must_use]
    pub fn with_added_extension<S: AsRef<OsStr>>(&self, extension: S) -> Self {
        Self(self.0.with_added_extension(extension))
    }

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
    };

    use super::*;
    use crate::path;

    #[test]
    fn absolutize_resolves_dot_components_lexically() -> io::Result<()> {
        let expected = path!(env::current_dir()?) / "b";
        for input in [path!("a/../b"), expected.clone(), &expected / "." / "c" / ".." / ""] {
            assert_eq!(input.absolutize()?, expected);
        }

        Ok(())
    }

    #[test]
    fn join_div_and_with_file_name_preserve_std_path_spelling() {
        for (base, rhs) in [
            ("", "./file"),
            ("base", "sub"),
            ("a//b/./", ""),
            ("a/.", "file"),
            ("a/..", "file"),
            ("..", "file"),
            ("/", "file"),
            ("a/file", "/rooted"),
            (r"C:\a\file", r"\rooted"),
            (r"C:\a\file", r"D:relative"),
            (r"C:\base", r"D:\abs"),
            (r"\\?\C:\a\file", r"..\b\.\file"),
        ] {
            let path = Path::new(base);
            let base = StdPath::new(base);
            let joined = base.join(rhs);
            assert_eq!(path.join(rhs).as_os_str(), joined.as_os_str());
            assert_eq!((&path / rhs).as_os_str(), joined.as_os_str());
            assert_eq!((path.clone() / rhs).as_os_str(), joined.as_os_str());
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
    fn absolutize_from_resolves_against_the_supplied_base() {
        let base = if cfg!(windows) { r"C:\base" } else { "/base" };
        for (input, base, expected) in [
            ("", base, Path::new(base)),
            ("a/../b", base, Path::new(base).join("b")),
            ("../../b", base, Path::new(base).with_file_name("b")),
            ("a/../b", "rel", path!("rel") / "b"),
        ] {
            assert_eq!(Path::new(input).absolutize_from(base), expected);
        }
    }

    #[cfg(all(unix, not(target_os = "cygwin")))]
    #[test]
    fn absolutize_from_preserves_base_components_and_non_utf8_names() {
        use std::os::unix::ffi::OsStrExt;

        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"", b"//a///b/.", b"//a///b/."),
            (b"x", b".", b"./x"),
            (b"./x", b"./rel", b"./rel/x"),
            (b"x", b"/", b"/x"),
            (b"x", b"/base/", b"/base/x"),
            (b"..", b"/", b"/"),
            (b"a/..", b"", b""),
            (b"...", b"", b"..."),
            (b"x/../../y", b"./a/../b/", b"./a/../y"),
            (b"../../x", b"rel", b"x"),
            (b"/", b"unused", b"/"),
            (b"/..", b"unused", b"/"),
            (b"/.hidden/a..b", b"unused", b"/.hidden/a..b"),
            (b"//a/../.././\xff//", b"unused", b"/\xff"),
            (b"a/\xff/../../\0y", b"base", b"base/\0y"),
            (
                "a/../e\u{301}\u{200b} b".as_bytes(),
                b"",
                "e\u{301}\u{200b} b".as_bytes(),
            ),
        ];

        for &(path, base, expected) in cases {
            let result = Path::new(OsStr::from_bytes(path)).absolutize_from(OsStr::from_bytes(base));
            assert_eq!(result.as_os_str().as_bytes(), expected);
        }
    }
}

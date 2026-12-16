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

/// Comparison and hashing follow [`PathBuf`] components. The `/` operator follows [`Path::join`].
/// [`Path::with_extension`] and [`Path::with_added_extension`] panic if the extension contains a path separator.
///
/// Serialization requires UTF-8. [`fmt::Display`] replaces invalid Unicode with `U+FFFD`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, AsRef, From, Into)]
#[as_ref(StdPath, OsStr, PathBuf)]
#[from(&str, &OsStr, &StdPath, &PathBuf, String, std::ffi::OsString, PathBuf)]
#[serde(transparent)]
pub struct Path(PathBuf);

// A blanket impl for all AsRef<StdPath> types would prevent downstream types from implementing the filesystem traits.
pub(crate) trait FsPath: AsRef<StdPath> {}

impl FsPath for Path {}

impl FsPath for StdPath {}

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

        // A dot component touches a slash or a path boundary on each side. Either direction
        // can prove the spelling is already usable, including hidden and dot-suffixed names.
        fn plain(bytes: &[u8]) -> bool {
            fn clear_neighbors<const SLASH: usize>(bytes: &[u8]) -> bool {
                !bytes.array_windows::<2>().fold(false, |found, pair| {
                    found | ((pair[SLASH] == b'/') & matches!(pair[1 - SLASH], b'/' | b'.'))
                })
            }

            (!bytes.starts_with(b".") && clear_neighbors::<0>(bytes))
                || (!bytes.ends_with(b".") && clear_neighbors::<1>(bytes))
        }

        let base_bytes = base.as_os_str().as_bytes();
        let plain_base = plain(base_bytes).then(|| base_bytes.strip_suffix(b"/").unwrap_or(base_bytes));
        if let Some(prefix) = plain_base
            && plain(bytes)
        {
            let path = bytes.strip_suffix(b"/").filter(|p| !p.is_empty()).unwrap_or(bytes);
            if base_bytes.is_empty() {
                return Self::from(OsStr::from_bytes(path));
            }

            return Self(OsString::from_vec([prefix, b"/", path].concat()).into());
        }

        // Only parents in the input cancel components. Parents remaining in the base are literal.
        fn visit_components_rev(
            path: &[u8],
            base: &StdPath,
            plain_base: Option<&[u8]>,
            mut visit: impl FnMut(&[u8]) -> bool,
        ) {
            let mut parents = 0;
            for part in path.rsplit(|&byte| byte == b'/') {
                match part {
                    b"" | b"." => {},
                    b".." => parents += 1,
                    _ if parents != 0 => parents -= 1,
                    _ if !visit(part) => return,
                    _ => {},
                }
            }

            if let Some(prefix) = plain_base {
                // The untouched base prefix can be copied as one span after consuming parents.
                let prefix = prefix.strip_prefix(b"/").unwrap_or(prefix);
                if let Some(part) = prefix.rsplitn(parents + 1, |&byte| byte == b'/').nth(parents)
                    && !part.is_empty()
                {
                    visit(part);
                }
            } else {
                for part in base.iter().rev().skip(parents) {
                    if part == "/" || !visit(part.as_bytes()) {
                        break;
                    }
                }
            }
        }

        let rooted = self.0.has_root() || base.has_root();
        let mut len = 0;
        visit_components_rev(bytes, base, plain_base, |part| {
            len += part.len() + 1;
            true
        });

        if len == 0 {
            return Self::new(if rooted { "/" } else { "" });
        }

        let mut end = len - usize::from(!rooted);
        let mut out = vec![b'/'; end];
        visit_components_rev(bytes, base, plain_base, |part| {
            let start = end - part.len();
            out[start..end].copy_from_slice(part);
            end = start.saturating_sub(1);
            end != 0
        });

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
        collections::BTreeMap,
        env,
    };

    use foldhash::HashMap;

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

        assert_eq!(HashMap::from_iter([(key.clone(), 1)]).get(query), Some(&1));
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
            (b"./x", b"/a//b", b"/a/b/x"),
            (b"x", b"/", b"/x"),
            (b"x", b"/base/", b"/base/x"),
            (b"\xffdir/.hidden/", b"/base/", b"/base/\xffdir/.hidden"),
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

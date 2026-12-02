#[cfg(unix)]
use std::os::unix::fs::{
    FileTypeExt,
    PermissionsExt,
};
use std::{
    ffi::OsString,
    fs::{
        self,
        DirEntry,
        File,
        FileTimes,
        FileType,
        Metadata,
        OpenOptions,
        Permissions,
    },
    io::{
        self,
        Write,
    },
    path::Path as StdPath,
    time::SystemTime,
};

use derive_more::From;
use serde::{
    Serialize,
    de::DeserializeOwned,
};

use crate::{
    Path,
    atomic_write::{
        self,
        PublishMode,
        TempGuard,
    },
};

/// Synchronous filesystem operations for [`Path`] and [`std::path::Path`].
///
/// Direct filesystem wrappers use the corresponding [`std::fs`] functions. `copy_file_sync`
/// calls [`fs::copy`], `try_exists_sync` calls [`fs::exists`], and `open*` use
/// [`File::open`] and [`OpenOptions::open`].
///
/// - Metadata and type checks follow symlinks unless they query the link itself. A missing path is
///   an error for type checks.
/// - Directory collection methods preserve filesystem iteration order and fail on the first entry error.
/// - `*_if_exists` methods convert only [`io::ErrorKind::NotFound`] to `None` or `false`.
/// - JSON methods expose filesystem error kinds through [`serde_json::Error::io_error_kind`].
pub trait SyncFsOps {
    /// # Errors
    ///
    /// Returns [`io::ErrorKind::InvalidInput`] when the destination has no file name. The same
    /// validation applies to [`Self::write_atomic_with_sync`] and its wrappers.
    fn atomic_writer_sync(&self) -> io::Result<AtomicWriter>;

    fn canonicalize_sync(&self) -> io::Result<Path>;

    #[cfg(unix)]
    fn chmod_sync(&self, mode: u32) -> io::Result<()>;

    #[cfg(unix)]
    fn chown_sync(&self, uid: Option<u32>, gid: Option<u32>) -> io::Result<()>;

    fn copy_file_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<u64>;

    fn create_dir_all_sync(&self) -> io::Result<()>;

    fn create_dir_sync(&self) -> io::Result<()>;

    /// Succeeds without changes when there is no lexical parent.
    fn create_parent_dir_all_sync(&self) -> io::Result<()>;

    /// Creates missing directories and follows a symlink at `self`. Child symlinks are removed
    /// without following them. Keep the directory path stable during iteration, as children are
    /// removed by path and a failure can leave some entries removed.
    fn empty_dir_sync(&self) -> io::Result<()>;

    fn try_exists_sync(&self) -> io::Result<bool>;

    fn hard_link_to_sync(&self, target: impl AsRef<StdPath>) -> io::Result<()>;

    #[cfg(unix)]
    fn is_block_device_sync(&self) -> io::Result<bool>;

    #[cfg(unix)]
    fn is_char_device_sync(&self) -> io::Result<bool>;

    fn is_dir_sync(&self) -> io::Result<bool>;

    #[cfg(unix)]
    fn is_fifo_sync(&self) -> io::Result<bool>;

    fn is_file_sync(&self) -> io::Result<bool>;

    #[cfg(unix)]
    fn is_socket_sync(&self) -> io::Result<bool>;

    fn is_symlink_sync(&self) -> io::Result<bool>;

    fn metadata_if_exists_sync(&self) -> io::Result<Option<Metadata>>;

    fn metadata_sync(&self) -> io::Result<Metadata>;

    fn open_sync(&self) -> io::Result<File>;

    fn open_with_options_sync(&self, options: &OpenOptions) -> io::Result<File>;

    /// Syncs the source file before moving it with [`fs::rename`]. Keep the source name bound to
    /// the same file throughout the operation. On Windows, the source must be writable so its
    /// buffers can be flushed. See [`Self::write_atomic_with_sync`] for directory syncing and retries.
    ///
    /// # Errors
    ///
    /// Returns [`io::ErrorKind::InvalidInput`] for a symlink or other non-regular source.
    fn persist_to_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<Path>;

    fn read_dir_entries_sync(&self) -> io::Result<Vec<PathEntry>>;

    fn read_dir_names_lossy_sync(&self) -> io::Result<Vec<String>>;

    fn read_dir_paths_sync(&self) -> io::Result<Vec<Path>>;

    fn read_dir_if_exists_sync(&self) -> io::Result<Option<ReadDir>>;

    fn read_dir_sync(&self) -> io::Result<ReadDir>;

    fn read_if_exists_sync(&self) -> io::Result<Option<Vec<u8>>>;

    fn read_json_sync<T: DeserializeOwned>(&self) -> serde_json::Result<T>;

    fn read_link_sync(&self) -> io::Result<Path>;

    fn read_sync(&self) -> io::Result<Vec<u8>>;

    fn read_to_string_if_exists_sync(&self) -> io::Result<Option<String>>;

    fn read_to_string_sync(&self) -> io::Result<String>;

    fn remove_dir_all_sync(&self) -> io::Result<()>;

    fn remove_dir_sync(&self) -> io::Result<()>;

    fn remove_file_if_exists_sync(&self) -> io::Result<bool>;

    fn remove_file_sync(&self) -> io::Result<()>;

    /// [`Self::persist_to_sync`] additionally syncs the file before renaming.
    fn rename_to_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<Path>;

    fn set_permissions_sync(&self, permissions: Permissions) -> io::Result<()>;

    /// A relative `target` resolves against the link's directory.
    #[cfg(unix)]
    fn symlink_to_sync(&self, target: impl AsRef<StdPath>) -> io::Result<()>;

    fn symlink_metadata_if_exists_sync(&self) -> io::Result<Option<Metadata>>;

    fn symlink_metadata_sync(&self) -> io::Result<Metadata>;

    /// Updates the modification time of an existing file or directory. Follows symlinks and
    /// creates an empty file at a missing target.
    fn touch_sync(&self) -> io::Result<()>;

    /// Uses the replacement behavior documented in [`Self::write_atomic_with_sync`].
    fn write_atomic_sync(&self, contents: impl AsRef<[u8]>) -> io::Result<()>;

    /// Runs `prepare` after setting the temporary sibling's permissions and before writing any
    /// contents. `prepare` may change metadata in place and must leave the file and its contents intact.
    ///
    /// On Unix the replacement copies the existing regular file's `0o777` permission bits and
    /// retains the temporary file's owner. Creation requests `0o600`, subject to the umask or
    /// default ACL. On Windows the temporary file inherits the directory ACL.
    ///
    /// Readers see the old file or the fully written replacement. The staged file is synced before
    /// rename, which replaces a destination symlink itself. The temporary path must stay bound to
    /// the staged file until publication, and cleanup after a failure is best effort.
    ///
    /// Publication requires write access to the destination directory. On Unix it opens the
    /// directory for reading first and syncs it after the destination changes, so syncing the
    /// directory can fail after replacement. On Windows rename retries sharing, lock, and
    /// access-denied errors for about one second.
    fn write_atomic_with_sync(
        &self,
        contents: impl AsRef<[u8]>,
        prepare: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()>;

    fn write_json_pretty_atomic_sync<T: Serialize + ?Sized>(&self, data: &T) -> serde_json::Result<()>;

    fn write_json_pretty_sync<T: Serialize + ?Sized>(&self, data: &T) -> serde_json::Result<()>;

    fn write_sync(&self, contents: impl AsRef<[u8]>) -> io::Result<()>;
}

// Keep downstream AsRef<StdPath> types free to implement SyncFsOps themselves.
trait SyncPath: AsRef<StdPath> {}

impl SyncPath for Path {}

impl SyncPath for StdPath {}

impl<P: SyncPath + ?Sized> SyncFsOps for P {
    fn atomic_writer_sync(&self) -> io::Result<AtomicWriter> {
        let dest = self.as_ref();
        let (temp, file, permissions) = atomic_write::stage(dest)?;
        let inherited = match permissions {
            Some(inherited) => Some(InheritedMode {
                created: file.metadata()?.permissions(),
                inherited,
            }),
            None => None,
        };

        Ok(AtomicWriter {
            file,
            dest: Path::from(dest),
            temp,
            inherited,
        })
    }

    fn canonicalize_sync(&self) -> io::Result<Path> {
        fs::canonicalize(self).map(Path::from)
    }

    #[cfg(unix)]
    fn chmod_sync(&self, mode: u32) -> io::Result<()> {
        fs::set_permissions(self, Permissions::from_mode(mode))
    }

    #[cfg(unix)]
    fn chown_sync(&self, uid: Option<u32>, gid: Option<u32>) -> io::Result<()> {
        std::os::unix::fs::chown(self, uid, gid)
    }

    fn copy_file_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<u64> {
        fs::copy(self, dest)
    }

    fn create_dir_all_sync(&self) -> io::Result<()> {
        fs::create_dir_all(self)
    }

    fn create_dir_sync(&self) -> io::Result<()> {
        fs::create_dir(self)
    }

    fn create_parent_dir_all_sync(&self) -> io::Result<()> {
        self.as_ref().parent().map_or(Ok(()), fs::create_dir_all)
    }

    fn empty_dir_sync(&self) -> io::Result<()> {
        #[cfg(windows)]
        use std::os::windows::fs::FileTypeExt;

        if !self.try_exists_sync()? {
            return self.create_dir_all_sync();
        }

        for entry in fs::read_dir(self)? {
            let entry = entry?;
            let entry_path = entry.path();
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                fs::remove_dir_all(entry_path)?;
            } else {
                // A Windows directory symlink must be removed as a directory.
                #[cfg(windows)]
                if file_type.is_symlink_dir() {
                    fs::remove_dir(entry_path)?;
                    continue;
                }

                fs::remove_file(entry_path)?;
            }
        }

        Ok(())
    }

    fn try_exists_sync(&self) -> io::Result<bool> {
        fs::exists(self)
    }

    fn hard_link_to_sync(&self, target: impl AsRef<StdPath>) -> io::Result<()> {
        fs::hard_link(target, self)
    }

    #[cfg(unix)]
    fn is_block_device_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.file_type().is_block_device())
    }

    #[cfg(unix)]
    fn is_char_device_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.file_type().is_char_device())
    }

    fn is_dir_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.is_dir())
    }

    #[cfg(unix)]
    fn is_fifo_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.file_type().is_fifo())
    }

    fn is_file_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.is_file())
    }

    #[cfg(unix)]
    fn is_socket_sync(&self) -> io::Result<bool> {
        Ok(self.metadata_sync()?.file_type().is_socket())
    }

    fn is_symlink_sync(&self) -> io::Result<bool> {
        Ok(self.symlink_metadata_sync()?.file_type().is_symlink())
    }

    fn metadata_if_exists_sync(&self) -> io::Result<Option<Metadata>> {
        none_if_not_found(self.metadata_sync())
    }

    fn metadata_sync(&self) -> io::Result<Metadata> {
        fs::metadata(self)
    }

    fn open_sync(&self) -> io::Result<File> {
        File::open(self)
    }

    fn open_with_options_sync(&self, options: &OpenOptions) -> io::Result<File> {
        options.open(self)
    }

    fn persist_to_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<Path> {
        atomic_write::persist(self.as_ref(), dest.as_ref())?;
        Ok(Path::new(dest))
    }

    fn read_dir_entries_sync(&self) -> io::Result<Vec<PathEntry>> {
        self.read_dir_sync()?.collect()
    }

    fn read_dir_names_lossy_sync(&self) -> io::Result<Vec<String>> {
        self.read_dir_sync()?
            .map(|entry| entry.map(|entry| name_lossy(entry.file_name())))
            .collect()
    }

    fn read_dir_paths_sync(&self) -> io::Result<Vec<Path>> {
        self.read_dir_sync()?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect()
    }

    fn read_dir_if_exists_sync(&self) -> io::Result<Option<ReadDir>> {
        none_if_not_found(self.read_dir_sync())
    }

    fn read_dir_sync(&self) -> io::Result<ReadDir> {
        fs::read_dir(self).map(ReadDir)
    }

    fn read_if_exists_sync(&self) -> io::Result<Option<Vec<u8>>> {
        none_if_not_found(self.read_sync())
    }

    fn read_json_sync<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_slice(&self.read_sync().map_err(serde_json::Error::io)?)
    }

    fn read_link_sync(&self) -> io::Result<Path> {
        fs::read_link(self).map(Path::from)
    }

    fn read_sync(&self) -> io::Result<Vec<u8>> {
        fs::read(self)
    }

    fn read_to_string_if_exists_sync(&self) -> io::Result<Option<String>> {
        none_if_not_found(self.read_to_string_sync())
    }

    fn read_to_string_sync(&self) -> io::Result<String> {
        fs::read_to_string(self)
    }

    fn remove_dir_all_sync(&self) -> io::Result<()> {
        fs::remove_dir_all(self)
    }

    fn remove_dir_sync(&self) -> io::Result<()> {
        fs::remove_dir(self)
    }

    fn remove_file_if_exists_sync(&self) -> io::Result<bool> {
        Ok(none_if_not_found(self.remove_file_sync())?.is_some())
    }

    fn remove_file_sync(&self) -> io::Result<()> {
        fs::remove_file(self)
    }

    fn rename_to_sync(&self, dest: impl AsRef<StdPath>) -> io::Result<Path> {
        fs::rename(self, &dest)?;
        Ok(Path::new(dest))
    }

    fn set_permissions_sync(&self, permissions: Permissions) -> io::Result<()> {
        fs::set_permissions(self, permissions)
    }

    #[cfg(unix)]
    fn symlink_to_sync(&self, target: impl AsRef<StdPath>) -> io::Result<()> {
        std::os::unix::fs::symlink(target, self)
    }

    fn symlink_metadata_if_exists_sync(&self) -> io::Result<Option<Metadata>> {
        none_if_not_found(self.symlink_metadata_sync())
    }

    fn symlink_metadata_sync(&self) -> io::Result<Metadata> {
        fs::symlink_metadata(self)
    }

    fn touch_sync(&self) -> io::Result<()> {
        // Opening only when missing keeps `touch` working on directories and read-only files.
        if !self.try_exists_sync()? {
            OpenOptions::new().write(true).create(true).truncate(false).open(self)?;
        }

        fs::set_times(self, FileTimes::new().set_modified(SystemTime::now()))
    }

    fn write_atomic_sync(&self, contents: impl AsRef<[u8]>) -> io::Result<()> {
        self.write_atomic_with_sync(contents, |_| Ok(()))
    }

    fn write_atomic_with_sync(
        &self,
        contents: impl AsRef<[u8]>,
        prepare: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        let dest = self.as_ref();
        let (temp, mut file, inherited) = atomic_write::stage(dest)?;
        if let Some(mode) = inherited {
            file.set_permissions(mode)?;
        }

        prepare(&temp.path)?;
        file.write_all(contents.as_ref())?;
        atomic_write::publish(file, temp, dest, PublishMode::Replace)
    }

    fn write_json_pretty_atomic_sync<T: Serialize + ?Sized>(&self, data: &T) -> serde_json::Result<()> {
        self.write_atomic_sync(serde_json::to_vec_pretty(data)?)
            .map_err(serde_json::Error::io)
    }

    fn write_json_pretty_sync<T: Serialize + ?Sized>(&self, data: &T) -> serde_json::Result<()> {
        self.write_sync(serde_json::to_vec_pretty(data)?)
            .map_err(serde_json::Error::io)
    }

    fn write_sync(&self, contents: impl AsRef<[u8]>) -> io::Result<()> {
        fs::write(self, contents)
    }
}

/// Uses [`DirEntry::metadata`] and [`DirEntry::file_type`], which query symlinks themselves.
/// On Unix an entry can keep its directory's file descriptor open after the iterator is dropped.
#[derive(Debug, From)]
pub struct PathEntry(DirEntry);

impl PathEntry {
    pub fn path(&self) -> Path {
        Path::from(self.0.path())
    }

    pub fn file_name(&self) -> OsString {
        self.0.file_name()
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        self.0.metadata()
    }

    pub fn file_type(&self) -> io::Result<FileType> {
        self.0.file_type()
    }

    pub fn as_dir_entry(&self) -> &DirEntry {
        &self.0
    }

    pub fn into_dir_entry(self) -> DirEntry {
        self.0
    }
}

/// Writes remain in a temporary sibling until commit. Dropping the writer attempts to remove it.
///
/// On Unix the inherited permissions described in [`SyncFsOps::write_atomic_with_sync`] are
/// applied at commit if the temporary permissions still match their initial value. This allows
/// writes by path even when the destination's mode is read-only.
#[derive(Debug)]
pub struct AtomicWriter {
    // Close the file before the temporary path is removed by the guard.
    file: File,
    dest: Path,
    temp: TempGuard,
    inherited: Option<InheritedMode>,
}

#[derive(Debug)]
struct InheritedMode {
    created: Permissions,
    inherited: Permissions,
}

impl AtomicWriter {
    /// Writes through this path must be in place so commit syncs and publishes the same file.
    pub fn path(&self) -> &Path {
        &self.temp.path
    }

    pub fn file(&self) -> &File {
        &self.file
    }

    pub fn file_mut(&mut self) -> &mut File {
        &mut self.file
    }

    /// Publishes using the replacement behavior in [`SyncFsOps::write_atomic_with_sync`].
    pub fn commit(self) -> io::Result<()> {
        self.finish(PublishMode::Replace)
    }

    /// Publishes through [`fs::hard_link`], which requires filesystem support and returns
    /// [`io::ErrorKind::AlreadyExists`] for an existing destination.
    /// On Unix, a failure to sync the parent directory is reported after the destination link exists.
    pub fn commit_noclobber(self) -> io::Result<()> {
        self.finish(PublishMode::NoClobber)
    }

    fn finish(self, publish_mode: PublishMode) -> io::Result<()> {
        if let Some(mode) = self.inherited
            && self.file.metadata()?.permissions() == mode.created
        {
            self.file.set_permissions(mode.inherited)?;
        }

        atomic_write::publish(self.file, self.temp, &self.dest, publish_mode)
    }
}

impl Write for AtomicWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[derive(Debug)]
pub struct ReadDir(fs::ReadDir);

impl Iterator for ReadDir {
    type Item = io::Result<PathEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|entry| entry.map(PathEntry))
    }
}

#[cfg(unix)]
pub(crate) fn name_lossy(name: OsString) -> String {
    use std::os::unix::ffi::OsStringExt;

    String::from_utf8(name.into_vec()).unwrap_or_else(std::string::FromUtf8Error::into_utf8_lossy)
}

#[cfg(not(unix))]
pub(crate) fn name_lossy(name: OsString) -> String {
    name.into_string()
        .unwrap_or_else(|name| name.to_string_lossy().into_owned())
}

pub(crate) fn none_if_not_found<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

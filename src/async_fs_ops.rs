#[cfg(unix)]
use std::os::unix::fs::{
    FileTypeExt,
    PermissionsExt,
};
use std::{
    ffi::OsString,
    fs::{
        FileType,
        Metadata,
        Permissions,
    },
    future::poll_fn,
    io,
    path::Path as StdPath,
    task::{
        Context,
        Poll,
    },
};

use derive_more::From;
use serde::{
    Serialize,
    de::DeserializeOwned,
};
use tokio::fs::{
    self,
    DirEntry,
    File,
    OpenOptions,
};

use crate::{
    Path,
    atomic_write,
    path::FsPath,
    sync_fs_ops::{
        SyncFsOps,
        name_lossy,
        none_if_not_found,
    },
};

/// Async counterparts of [`SyncFsOps`]. Direct filesystem wrappers use [`tokio::fs`].
///
/// `create_dir_all_with_mode`, `empty_dir`, `remove_stale_atomic_writes`, `touch`, `write_atomic*`,
/// `write_json_pretty_atomic`, `persist_to`, and `chown` each run their filesystem work in one
/// Tokio blocking task and report its panics as [`io::Error`]. `write_atomic*` copy `contents`
/// before submitting the task.
/// JSON serialization and deserialization run on the polling thread.
///
/// On a borrowed [`std::path::Path`], inherent methods take precedence. Use
/// `AsyncFsOps::metadata(path).await` for the async call.
///
/// # Panics
///
/// Polling outside a Tokio runtime panics once the operation submits blocking work.
///
/// # Cancellation safety
///
/// Work already submitted to the blocking pool can still change the filesystem after its
/// future is dropped.
#[async_trait::async_trait]
pub trait AsyncFsOps {
    async fn canonicalize(&self) -> io::Result<Path>;

    #[cfg(unix)]
    async fn chmod(&self, mode: u32) -> io::Result<()>;

    #[cfg(unix)]
    async fn chown(&self, uid: Option<u32>, gid: Option<u32>) -> io::Result<()>;

    async fn copy_file(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<u64>;

    async fn create_dir_all(&self) -> io::Result<()>;

    /// See [`SyncFsOps::create_dir_all_with_mode_sync`].
    #[cfg(unix)]
    async fn create_dir_all_with_mode(&self, mode: u32) -> io::Result<()>;

    async fn create_dir(&self) -> io::Result<()>;

    async fn create_parent_dir_all(&self) -> io::Result<()>;

    async fn empty_dir(&self) -> io::Result<()>;

    async fn try_exists(&self) -> io::Result<bool>;

    async fn hard_link_to(&self, target: impl AsRef<StdPath> + Send) -> io::Result<()>;

    #[cfg(unix)]
    async fn is_block_device(&self) -> io::Result<bool>;

    #[cfg(unix)]
    async fn is_char_device(&self) -> io::Result<bool>;

    async fn is_dir(&self) -> io::Result<bool>;

    #[cfg(unix)]
    async fn is_fifo(&self) -> io::Result<bool>;

    async fn is_file(&self) -> io::Result<bool>;

    #[cfg(unix)]
    async fn is_socket(&self) -> io::Result<bool>;

    async fn is_symlink(&self) -> io::Result<bool>;

    async fn metadata_if_exists(&self) -> io::Result<Option<Metadata>>;

    async fn metadata(&self) -> io::Result<Metadata>;

    async fn open(&self) -> io::Result<File>;

    async fn open_with_options(&self, options: &OpenOptions) -> io::Result<File>;

    async fn persist_to(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<Path>;

    async fn read_dir_if_exists(&self) -> io::Result<Option<AsyncReadDir>>;

    async fn read_dir(&self) -> io::Result<AsyncReadDir>;

    /// See [`SyncFsOps::remove_stale_atomic_writes_sync`].
    async fn remove_stale_atomic_writes(&self) -> io::Result<usize>;

    async fn read_dir_entries(&self) -> io::Result<Vec<AsyncPathEntry>>;

    async fn read_dir_names_lossy(&self) -> io::Result<Vec<String>>;

    async fn read_dir_paths(&self) -> io::Result<Vec<Path>>;

    async fn read_if_exists(&self) -> io::Result<Option<Vec<u8>>>;

    async fn read_json<T: DeserializeOwned>(&self) -> serde_json::Result<T>;

    async fn read_link(&self) -> io::Result<Path>;

    async fn read(&self) -> io::Result<Vec<u8>>;

    async fn read_to_string_if_exists(&self) -> io::Result<Option<String>>;

    async fn read_to_string(&self) -> io::Result<String>;

    async fn remove_dir_all(&self) -> io::Result<()>;

    async fn remove_dir(&self) -> io::Result<()>;

    async fn remove_file_if_exists(&self) -> io::Result<bool>;

    async fn remove_file(&self) -> io::Result<()>;

    async fn rename_to(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<Path>;

    async fn set_permissions(&self, permissions: Permissions) -> io::Result<()>;

    #[cfg(unix)]
    async fn symlink_to(&self, target: impl AsRef<StdPath> + Send) -> io::Result<()>;

    async fn symlink_metadata_if_exists(&self) -> io::Result<Option<Metadata>>;

    async fn symlink_metadata(&self) -> io::Result<Metadata>;

    async fn touch(&self) -> io::Result<()>;

    /// See [`SyncFsOps::write_atomic_sync`].
    async fn write_atomic(&self, contents: impl AsRef<[u8]> + Send) -> io::Result<()>;

    /// See [`SyncFsOps::write_atomic_with_mode_sync`].
    #[cfg(unix)]
    async fn write_atomic_with_mode(&self, contents: impl AsRef<[u8]> + Send, mode: u32) -> io::Result<()>;

    async fn write_json_pretty_atomic<T: Serialize + Sync + ?Sized>(&self, data: &T) -> serde_json::Result<()>;

    async fn write_json_pretty<T: Serialize + Sync + ?Sized>(&self, data: &T) -> serde_json::Result<()>;

    async fn write(&self, contents: impl AsRef<[u8]> + Send) -> io::Result<()>;
}

#[async_trait::async_trait]
impl<P: FsPath + Sync + ?Sized> AsyncFsOps for P {
    async fn canonicalize(&self) -> io::Result<Path> {
        fs::canonicalize(self).await.map(Path::from)
    }

    #[cfg(unix)]
    async fn chmod(&self, mode: u32) -> io::Result<()> {
        fs::set_permissions(self, Permissions::from_mode(mode)).await
    }

    #[cfg(unix)]
    async fn chown(&self, uid: Option<u32>, gid: Option<u32>) -> io::Result<()> {
        run_blocking(self.as_ref(), move |path| path.chown_sync(uid, gid)).await
    }

    async fn copy_file(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<u64> {
        fs::copy(self, dest).await
    }

    async fn create_dir_all(&self) -> io::Result<()> {
        fs::create_dir_all(self).await
    }

    #[cfg(unix)]
    async fn create_dir_all_with_mode(&self, mode: u32) -> io::Result<()> {
        run_blocking(self.as_ref(), move |path| path.create_dir_all_with_mode_sync(mode)).await
    }

    async fn create_dir(&self) -> io::Result<()> {
        fs::create_dir(self).await
    }

    async fn create_parent_dir_all(&self) -> io::Result<()> {
        match self.as_ref().parent() {
            Some(parent) => fs::create_dir_all(parent).await,
            None => Ok(()),
        }
    }

    async fn empty_dir(&self) -> io::Result<()> {
        run_blocking(self.as_ref(), SyncFsOps::empty_dir_sync).await
    }

    async fn try_exists(&self) -> io::Result<bool> {
        fs::try_exists(self).await
    }

    async fn hard_link_to(&self, target: impl AsRef<StdPath> + Send) -> io::Result<()> {
        fs::hard_link(target, self).await
    }

    #[cfg(unix)]
    async fn is_block_device(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.file_type().is_block_device())
    }

    #[cfg(unix)]
    async fn is_char_device(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.file_type().is_char_device())
    }

    async fn is_dir(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.is_dir())
    }

    #[cfg(unix)]
    async fn is_fifo(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.file_type().is_fifo())
    }

    async fn is_file(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.is_file())
    }

    #[cfg(unix)]
    async fn is_socket(&self) -> io::Result<bool> {
        Ok(fs::metadata(self).await?.file_type().is_socket())
    }

    async fn is_symlink(&self) -> io::Result<bool> {
        Ok(fs::symlink_metadata(self).await?.file_type().is_symlink())
    }

    async fn metadata_if_exists(&self) -> io::Result<Option<Metadata>> {
        none_if_not_found(fs::metadata(self).await)
    }

    async fn metadata(&self) -> io::Result<Metadata> {
        fs::metadata(self).await
    }

    async fn open(&self) -> io::Result<File> {
        File::open(self).await
    }

    async fn open_with_options(&self, options: &OpenOptions) -> io::Result<File> {
        options.open(self).await
    }

    async fn persist_to(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<Path> {
        let dest = Path::new(dest);
        run_blocking(self.as_ref(), move |source| {
            atomic_write::persist(source, &dest)?;
            Ok(dest)
        })
        .await
    }

    async fn read_dir_if_exists(&self) -> io::Result<Option<AsyncReadDir>> {
        none_if_not_found(fs::read_dir(self).await.map(AsyncReadDir))
    }

    async fn read_dir(&self) -> io::Result<AsyncReadDir> {
        fs::read_dir(self).await.map(AsyncReadDir)
    }

    async fn remove_stale_atomic_writes(&self) -> io::Result<usize> {
        run_blocking(self.as_ref(), SyncFsOps::remove_stale_atomic_writes_sync).await
    }

    async fn read_dir_entries(&self) -> io::Result<Vec<AsyncPathEntry>> {
        collect_dir(self.as_ref(), AsyncPathEntry).await
    }

    async fn read_dir_names_lossy(&self) -> io::Result<Vec<String>> {
        collect_dir(self.as_ref(), |entry| name_lossy(entry.file_name())).await
    }

    async fn read_dir_paths(&self) -> io::Result<Vec<Path>> {
        collect_dir(self.as_ref(), |entry| Path::from(entry.path())).await
    }

    async fn read_if_exists(&self) -> io::Result<Option<Vec<u8>>> {
        none_if_not_found(fs::read(self).await)
    }

    async fn read_json<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_slice(&fs::read(self).await.map_err(serde_json::Error::io)?)
    }

    async fn read_link(&self) -> io::Result<Path> {
        fs::read_link(self).await.map(Path::from)
    }

    async fn read(&self) -> io::Result<Vec<u8>> {
        fs::read(self).await
    }

    async fn read_to_string_if_exists(&self) -> io::Result<Option<String>> {
        none_if_not_found(fs::read_to_string(self).await)
    }

    async fn read_to_string(&self) -> io::Result<String> {
        fs::read_to_string(self).await
    }

    async fn remove_dir_all(&self) -> io::Result<()> {
        fs::remove_dir_all(self).await
    }

    async fn remove_dir(&self) -> io::Result<()> {
        fs::remove_dir(self).await
    }

    async fn remove_file_if_exists(&self) -> io::Result<bool> {
        Ok(none_if_not_found(fs::remove_file(self).await)?.is_some())
    }

    async fn remove_file(&self) -> io::Result<()> {
        fs::remove_file(self).await
    }

    async fn rename_to(&self, dest: impl AsRef<StdPath> + Send) -> io::Result<Path> {
        fs::rename(self, dest.as_ref()).await?;
        Ok(Path::new(dest))
    }

    async fn set_permissions(&self, permissions: Permissions) -> io::Result<()> {
        fs::set_permissions(self, permissions).await
    }

    #[cfg(unix)]
    async fn symlink_to(&self, target: impl AsRef<StdPath> + Send) -> io::Result<()> {
        fs::symlink(target, self).await
    }

    async fn symlink_metadata_if_exists(&self) -> io::Result<Option<Metadata>> {
        none_if_not_found(fs::symlink_metadata(self).await)
    }

    async fn symlink_metadata(&self) -> io::Result<Metadata> {
        fs::symlink_metadata(self).await
    }

    async fn touch(&self) -> io::Result<()> {
        run_blocking(self.as_ref(), SyncFsOps::touch_sync).await
    }

    async fn write_atomic(&self, contents: impl AsRef<[u8]> + Send) -> io::Result<()> {
        write_atomic_owned(self.as_ref(), contents.as_ref().to_vec(), None).await
    }

    #[cfg(unix)]
    async fn write_atomic_with_mode(&self, contents: impl AsRef<[u8]> + Send, mode: u32) -> io::Result<()> {
        write_atomic_owned(self.as_ref(), contents.as_ref().to_vec(), Some(mode)).await
    }

    async fn write_json_pretty_atomic<T: Serialize + Sync + ?Sized>(&self, data: &T) -> serde_json::Result<()> {
        write_atomic_owned(self.as_ref(), serde_json::to_vec_pretty(data)?, None)
            .await
            .map_err(serde_json::Error::io)
    }

    async fn write_json_pretty<T: Serialize + Sync + ?Sized>(&self, data: &T) -> serde_json::Result<()> {
        fs::write(self, serde_json::to_vec_pretty(data)?)
            .await
            .map_err(serde_json::Error::io)
    }

    async fn write(&self, contents: impl AsRef<[u8]> + Send) -> io::Result<()> {
        fs::write(self, contents).await
    }
}

async fn collect_dir<T>(path: &StdPath, map_entry: impl Fn(DirEntry) -> T) -> io::Result<Vec<T>> {
    let mut entries = Vec::new();
    let mut read_dir = fs::read_dir(path).await?;
    while let Some(entry) = read_dir.next_entry().await? {
        entries.push(map_entry(entry));
    }

    Ok(entries)
}

/// Shares the symlink and file descriptor behavior of [`crate::sync_fs_ops::PathEntry`].
/// Tokio dispatches [`DirEntry::metadata`] to its blocking pool. [`DirEntry::file_type`] can use a cached value.
#[derive(Debug, From)]
pub struct AsyncPathEntry(DirEntry);

impl AsyncPathEntry {
    pub fn path(&self) -> Path {
        Path::from(self.0.path())
    }

    pub fn file_name(&self) -> OsString {
        self.0.file_name()
    }

    pub async fn metadata(&self) -> io::Result<Metadata> {
        self.0.metadata().await
    }

    pub async fn file_type(&self) -> io::Result<FileType> {
        self.0.file_type().await
    }

    pub fn as_dir_entry(&self) -> &DirEntry {
        &self.0
    }

    pub fn into_dir_entry(self) -> DirEntry {
        self.0
    }
}

async fn write_atomic_owned(path: &StdPath, contents: Vec<u8>, mode: Option<u32>) -> io::Result<()> {
    run_blocking(path, move |path| {
        crate::sync_fs_ops::write_atomic(path, &contents, mode)
    })
    .await
}

async fn run_blocking<T: Send + 'static>(
    path: &StdPath,
    operation: impl FnOnce(&Path) -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    let path = Path::from(path);
    tokio::task::spawn_blocking(move || operation(&path)).await?
}

#[derive(Debug)]
pub struct AsyncReadDir(fs::ReadDir);

impl AsyncReadDir {
    /// Cancel safe, like [`tokio::fs::ReadDir::next_entry`].
    pub async fn next_entry(&mut self) -> io::Result<Option<AsyncPathEntry>> {
        poll_fn(|cx| self.poll_next_entry(cx)).await
    }

    pub fn poll_next_entry(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<Option<AsyncPathEntry>>> {
        self.0.poll_next_entry(cx).map_ok(|entry| entry.map(AsyncPathEntry))
    }
}

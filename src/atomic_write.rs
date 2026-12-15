#[cfg(unix)]
use std::fs::TryLockError;
#[cfg(not(windows))]
use std::fs::rename as rename_retrying;
use std::{
    ffi::OsStr,
    fs::{
        self,
        File,
        OpenOptions,
    },
    io::{
        self,
        Write,
    },
    path::Path as StdPath,
    process,
    sync::atomic::{
        AtomicU64,
        Ordering,
    },
    time::{
        SystemTime,
        UNIX_EPOCH,
    },
};

use crate::Path;

const TEMP_FILE_ATTEMPTS: u32 = 64;
static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Keep the open file after the guard in bindings so early returns close it before cleanup.
///
/// Returns the permissions the caller must apply before publication. `mode` is ignored off Unix.
pub(crate) fn stage(dest: &StdPath, mode: Option<u32>) -> io::Result<(TempGuard, File, Option<fs::Permissions>)> {
    if dest.file_name().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "atomic write path has no file name",
        ));
    }

    check_not_reserved(dest)?;

    #[cfg(unix)]
    let (create_mode, target) = {
        use std::os::unix::fs::PermissionsExt;

        // Owner read and write keep the temporary file writable by path; group and other bits
        // never exceed the target, so the staged contents are not exposed more widely than requested.
        // Special bits are left for the final chmod because writing clears setuid and setgid.
        match mode {
            Some(mode) => (mode & 0o777 | 0o600, Some(mode)),
            None => match crate::sync_fs_ops::none_if_not_found(fs::symlink_metadata(dest))? {
                Some(metadata) if metadata.is_file() => (0o600, Some(metadata.permissions().mode() & 0o777)),
                // Matches `fs::write`, letting the umask or a default ACL decide.
                _ => (0o666, None),
            },
        }
    };

    #[cfg(not(unix))]
    let (create_mode, target) = {
        let _ = mode;
        (0, None)
    };

    let (guard, file) = create_temp_sibling(dest, create_mode)?;
    #[cfg(unix)]
    let target = target.map(<fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode);

    Ok((guard, file, target))
}

#[derive(Clone, Copy)]
pub(crate) enum PublishMode {
    Replace,
    NoClobber,
}

/// The file is closed before publication: an open writable handle would make executing the
/// destination fail on Linux and block Windows readers that deny write sharing. A cleanup racing
/// into that gap makes publication fail with [`io::ErrorKind::NotFound`] and leaves `dest` intact.
pub(crate) fn publish(file: File, mut guard: TempGuard, dest: &StdPath, mode: PublishMode) -> io::Result<()> {
    file.sync_all()?;
    drop(file);
    place_durably(dest, |dest| {
        match mode {
            PublishMode::Replace => rename_retrying(&guard.path, dest)?,
            PublishMode::NoClobber => {
                fs::hard_link(&guard.path, dest)?;
                // A leftover name is unlocked, so `remove_stale` clears it.
                let _ = fs::remove_file(&guard.path);
            },
        }

        // Once published, the temporary name may be reused by another writer; never remove it again.
        guard.armed = false;
        Ok(())
    })
}

pub(crate) fn persist(source: &StdPath, dest: &StdPath) -> io::Result<()> {
    check_not_reserved(dest)?;
    // Renaming a symlink would publish the link, not the file that was just synced.
    if !fs::symlink_metadata(source)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "persist source is not a regular file",
        ));
    }

    // Windows requires write access to flush file buffers.
    #[cfg(windows)]
    let file = OpenOptions::new().write(true).open(source)?;
    #[cfg(not(windows))]
    let file = File::open(source)?;

    file.sync_all()?;
    drop(file);
    place_durably(dest, |dest| rename_retrying(source, dest))
}

/// Removes temporary files in `dir` whose writers are gone, returning how many were removed.
pub(crate) fn remove_stale(dir: &StdPath) -> io::Result<usize> {
    let mut removed = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !is_temp_name(&entry.file_name()) {
            continue;
        }

        // Without a type from the directory listing this stats the entry, which may be gone.
        let is_file =
            crate::sync_fs_ops::none_if_not_found(entry.file_type())?.is_some_and(|file_type| file_type.is_file());

        if is_file && remove_if_orphan(&entry.path())? {
            removed += 1;
        }
    }

    Ok(removed)
}

/// While the staged file stays open, [`remove_stale`] can tell it from an orphan: on Unix it holds
/// an `flock` lock; on Windows the open handle itself blocks the exclusive open used for cleanup.
#[derive(Debug)]
#[must_use]
pub(crate) struct TempGuard {
    pub(crate) path: Path,
    armed: bool,
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn create_temp_sibling(
    dest: &StdPath,
    #[cfg_attr(not(unix), expect(unused_variables, reason = "Unix only"))] mode: u32,
) -> io::Result<(TempGuard, File)> {
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;

    let parent = parent_or_current_dir(dest);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.subsec_nanos());

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(mode);

    for _ in 0..TEMP_FILE_ATTEMPTS {
        let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        // Keep the name short and independent of the destination to stay within name length limits.
        // `is_temp_name` must match this format.
        let mut buffer = [0; b".pathkit-ffffffff-ffffffff-ffffffffffffffff.tmp".len()];
        let mut remaining = &mut buffer[..];
        write!(remaining, ".pathkit-{:x}-{nanos:x}-{counter:x}.tmp", process::id())
            .expect("buffer fits two u32s and a u64 in hexadecimal");

        let unused = remaining.len();
        let name = str::from_utf8(&buffer[..buffer.len() - unused]).expect("hexadecimal name is ASCII");
        let path = crate::path::join(parent, StdPath::new(name));
        match options.open(&path) {
            // A failed claim means a cleaner took the name; leave it to the cleaner.
            Ok(file) if claim(&file, &path)? => return Ok((TempGuard { path, armed: true }, file)),
            Ok(_) => {},
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {},
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "failed to create a unique temporary file for atomic write",
    ))
}

fn is_temp_name(name: &OsStr) -> bool {
    let hex = |part: Option<&str>, max_len: usize| {
        part.is_some_and(|part| {
            (1..=max_len).contains(&part.len()) && part.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
    };

    let Some(core) = name
        .to_str()
        .and_then(|name| name.strip_prefix(".pathkit-"))
        .and_then(|name| name.strip_suffix(".tmp"))
    else {
        return false;
    };

    let mut parts = core.split('-');
    hex(parts.next(), 8) && hex(parts.next(), 8) && hex(parts.next(), 16) && parts.next().is_none()
}

/// Cleanup deletes any unlocked file with a temporary name, so such names are never published.
fn check_not_reserved(dest: &StdPath) -> io::Result<()> {
    // Win32 paths drop trailing periods and spaces from the final component.
    #[cfg(windows)]
    let reserved = dest
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| is_temp_name(OsStr::new(name.trim_end_matches(['.', ' ']))));

    #[cfg(not(windows))]
    let reserved = dest.file_name().is_some_and(is_temp_name);

    if reserved {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination name is reserved for atomic write temporary files",
        ));
    }

    Ok(())
}

/// Locks a newly created temporary file and checks that a cleaner did not remove its name first.
#[cfg(unix)]
fn claim(file: &File, path: &StdPath) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => same_file(file, path),
        Err(TryLockError::WouldBlock) => Ok(false),
        // Without lock support the file stays unprotected; cleanup then skips it as well.
        Err(TryLockError::Error(_)) => Ok(true),
    }
}

/// The handle opened at creation already blocks the exclusive open used for cleanup.
#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "Shares the Unix signature")]
fn claim(_file: &File, _path: &StdPath) -> io::Result<bool> {
    Ok(true)
}

#[cfg(unix)]
fn remove_if_orphan(path: &StdPath) -> io::Result<bool> {
    // NFS emulates an exclusive `flock` with a write lock, which needs a writable descriptor.
    let file = match OpenOptions::new().write(true).open(path) {
        Ok(file) => file,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied) => {
            return Ok(false);
        },
        Err(error) => return Err(error),
    };

    // Unsupported locking cannot prove the writer is gone. The identity check rejects a name
    // reused after the opened file was published.
    if file.try_lock().is_err() || !same_file(&file, path)? {
        return Ok(false);
    }

    crate::sync_fs_ops::none_if_not_found(fs::remove_file(path)).map(|removed| removed.is_some())
}

#[cfg(windows)]
fn remove_if_orphan(path: &StdPath) -> io::Result<bool> {
    use std::os::windows::fs::OpenOptionsExt;

    use windows_sys::Win32::{
        Foundation::ERROR_SHARING_VIOLATION,
        Storage::FileSystem::{
            DELETE,
            FILE_FLAG_DELETE_ON_CLOSE,
            FILE_FLAG_OPEN_REPARSE_POINT,
        },
    };

    // No sharing fails while any handle, including a live writer's, is open; closing deletes it.
    let result = OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(0)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path);

    match result {
        Ok(_) => Ok(true),
        Err(error)
            if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied)
                || error.raw_os_error() == i32::try_from(ERROR_SHARING_VIOLATION).ok() =>
        {
            Ok(false)
        },
        Err(error) => Err(error),
    }
}

#[cfg(not(any(unix, windows)))]
fn remove_if_orphan(_path: &StdPath) -> io::Result<bool> {
    Ok(false)
}

#[cfg(unix)]
fn same_file(file: &File, path: &StdPath) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let Some(named) = crate::sync_fs_ops::none_if_not_found(fs::symlink_metadata(path))? else {
        return Ok(false);
    };

    let opened = file.metadata()?;
    Ok(named.dev() == opened.dev() && named.ino() == opened.ino())
}

fn parent_or_current_dir(path: &StdPath) -> &StdPath {
    path.parent()
        .filter(|parent| !parent.is_empty())
        .unwrap_or_else(|| StdPath::new("."))
}

fn place_durably(dest: &StdPath, place: impl FnOnce(&StdPath) -> io::Result<()>) -> io::Result<()> {
    // Open the directory first so a missing read permission fails before anything is replaced.
    #[cfg(unix)]
    let dest_dir = File::open(parent_or_current_dir(dest))?;
    place(dest)?;

    #[cfg(unix)]
    dest_dir.sync_all()?;
    Ok(())
}

// Antivirus and search indexers can briefly deny rename access to either path.
#[cfg(windows)]
fn rename_retrying(source: &StdPath, dest: &StdPath) -> io::Result<()> {
    use std::{
        thread,
        time::Duration,
    };

    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED,
        ERROR_LOCK_VIOLATION,
        ERROR_SHARING_VIOLATION,
    };

    const RETRY_BUDGET: Duration = Duration::from_secs(1);
    const MAX_DELAY: Duration = Duration::from_millis(250);

    let mut delay = Duration::from_millis(10);
    let mut waited = Duration::ZERO;
    loop {
        let Err(error) = fs::rename(source, dest) else {
            return Ok(());
        };

        let transient = matches!(
            error.raw_os_error().and_then(|code| u32::try_from(code).ok()),
            Some(ERROR_ACCESS_DENIED | ERROR_LOCK_VIOLATION | ERROR_SHARING_VIOLATION)
        );

        if !transient || waited >= RETRY_BUDGET {
            return Err(error);
        }

        thread::sleep(delay);
        waited += delay;
        delay = (delay * 2).min(MAX_DELAY);
    }
}

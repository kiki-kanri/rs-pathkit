#[cfg(not(windows))]
use std::fs::rename as rename_retrying;
use std::{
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

pub(crate) fn publish(file: File, mut guard: TempGuard, dest: &StdPath, mode: PublishMode) -> io::Result<()> {
    place_durably(file, dest, |dest| {
        match mode {
            PublishMode::Replace => rename_retrying(&guard.path, dest)?,
            PublishMode::NoClobber => {
                fs::hard_link(&guard.path, dest)?;
                let _ = fs::remove_file(&guard.path);
            },
        }

        // Once published, the temporary name may be reused by another writer; never remove it again.
        guard.armed = false;
        Ok(())
    })
}

pub(crate) fn persist(source: &StdPath, dest: &StdPath) -> io::Result<()> {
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

    place_durably(file, dest, |dest| rename_retrying(source, dest))
}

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
        let mut buffer = [0; b".pathkit-ffffffff-ffffffff-ffffffffffffffff.tmp".len()];
        let mut remaining = &mut buffer[..];
        write!(remaining, ".pathkit-{:x}-{nanos:x}-{counter:x}.tmp", process::id())
            .expect("buffer fits two u32s and a u64 in hexadecimal");

        let unused = remaining.len();
        let name = str::from_utf8(&buffer[..buffer.len() - unused]).expect("hexadecimal name is ASCII");
        let path = crate::path::join(parent, StdPath::new(name));
        match options.open(&path) {
            Ok(file) => return Ok((TempGuard { path, armed: true }, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {},
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "failed to create a unique temporary file for atomic write",
    ))
}

fn parent_or_current_dir(path: &StdPath) -> &StdPath {
    path.parent()
        .filter(|parent| !parent.is_empty())
        .unwrap_or_else(|| StdPath::new("."))
}

fn place_durably(file: File, dest: &StdPath, place: impl FnOnce(&StdPath) -> io::Result<()>) -> io::Result<()> {
    file.sync_all()?;
    drop(file);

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

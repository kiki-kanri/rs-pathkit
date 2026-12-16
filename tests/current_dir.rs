//! Changes the working directory, so it stays in its own test binary.

use std::{
    env,
    io,
};

use pathkit::{
    path,
    sync_fs_ops::SyncFsOps,
};
use tempfile::tempdir;

#[test]
fn write_atomic_sync_stages_a_bare_file_name_in_the_current_directory() -> io::Result<()> {
    let directory = tempdir()?;
    let original = env::current_dir()?;
    env::set_current_dir(&directory)?;

    let result = path!("dest").write_atomic_sync(b"new");
    // Windows cannot remove the current directory when `directory` is dropped.
    env::set_current_dir(original)?;
    result?;

    assert_eq!((path!(&directory) / "dest").read_sync()?, b"new");
    assert_eq!(path!(&directory).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

use std::{
    ffi::{
        OsStr,
        OsString,
    },
    fs,
    io::{
        self,
        Write,
    },
    path::{
        Path as StdPath,
        PathBuf,
    },
    sync::Barrier,
    thread,
};

use pathkit::{
    Path,
    path,
    sync_fs_ops::{
        AtomicWriter,
        PathEntry,
        ReadDir,
        SyncFsOps,
    },
};
use tempfile::{
    NamedTempFile,
    tempdir,
};

const _: fn() = || {
    fn auto_traits<T: Send + Sync + Unpin>() {}

    fn fs_ops<T: SyncFsOps + ?Sized>() {}

    fn owned_path<
        T: std::ops::Deref<Target = StdPath>
            + std::borrow::Borrow<StdPath>
            + AsRef<Path>
            + AsRef<StdPath>
            + AsRef<OsStr>
            + AsRef<PathBuf>
            + From<PathBuf>
            + Into<PathBuf>
            + From<OsString>
            + From<String>
            + for<'a> From<&'a PathBuf>
            + for<'a> From<&'a StdPath>
            + for<'a> From<&'a OsStr>
            + for<'a> From<&'a str>
            + serde::Serialize
            + serde::de::DeserializeOwned,
    >() {
    }

    fn entry<T: From<fs::DirEntry>>() {}

    fn writer<T: Write>() {}

    fn entries<T: Iterator<Item = io::Result<PathEntry>>>() {}

    auto_traits::<Path>();
    auto_traits::<AtomicWriter>();
    auto_traits::<PathEntry>();
    auto_traits::<ReadDir>();
    fs_ops::<Path>();
    fs_ops::<StdPath>();
    owned_path::<Path>();
    entry::<PathEntry>();
    writer::<AtomicWriter>();
    entries::<ReadDir>();
};

#[test]
fn hard_link_to_and_rename_use_the_correct_paths() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let source = path!(&temp_dir) / "source.txt";
    let linked = path!(&temp_dir) / "hard-link.txt";
    let destination = path!(&temp_dir) / "moved.txt";
    fs::write(&source, b"original")?;

    linked.hard_link_to_sync(&source)?;
    fs::write(&linked, b"updated")?;
    assert_eq!(fs::read(&source)?, b"updated");

    assert_eq!(linked.rename_to_sync(&destination)?, destination);
    assert!(!linked.as_path().try_exists()?);
    assert_eq!(fs::read(&destination)?, b"updated");
    Ok(())
}

#[cfg(unix)]
#[test]
fn dangling_symlink_preserves_relative_target_and_only_has_link_metadata() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let link = path!(&temp_dir) / "link.txt";

    link.symlink_to_sync("missing.txt")?;

    assert!(link.is_symlink_sync()?);
    assert_eq!(link.read_link_sync()?, path!("missing.txt"));
    assert!(link.metadata_if_exists_sync()?.is_none());
    assert!(
        link.symlink_metadata_if_exists_sync()?
            .is_some_and(|metadata| metadata.file_type().is_symlink())
    );

    Ok(())
}

#[test]
fn if_exists_sync_methods_map_only_a_missing_path_to_none_or_false() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let file = path!(&temp_dir) / "file.txt";

    assert_eq!(file.read_if_exists_sync()?, None);
    assert_eq!(file.read_to_string_if_exists_sync()?, None);
    assert!(file.metadata_if_exists_sync()?.is_none());
    assert!(file.symlink_metadata_if_exists_sync()?.is_none());
    assert!(!file.remove_file_if_exists_sync()?);
    assert!(file.read_dir_if_exists_sync()?.is_none());

    file.write_sync(b"content")?;
    let mut entries = temp_dir.path().read_dir_if_exists_sync()?.expect("existing directory");
    assert_eq!(entries.next().expect("file entry")?.path(), file);
    assert_eq!(file.read_if_exists_sync()?.as_deref(), Some(b"content".as_slice()));
    assert_eq!(file.read_to_string_if_exists_sync()?.as_deref(), Some("content"));
    assert_eq!(file.metadata_if_exists_sync()?.map(|metadata| metadata.len()), Some(7));
    assert_eq!(
        file.symlink_metadata_if_exists_sync()?.map(|metadata| metadata.len()),
        Some(7)
    );

    assert!(file.remove_file_if_exists_sync()?);
    assert!(!file.try_exists_sync()?);
    Ok(())
}

#[test]
fn if_exists_sync_methods_propagate_errors_other_than_not_found() -> io::Result<()> {
    let file = NamedTempFile::new()?;
    for (path, expected) in [
        (file.path().join("invalid\0name"), io::ErrorKind::InvalidInput),
        #[cfg(unix)]
        (file.path().join("child"), io::ErrorKind::NotADirectory),
    ] {
        let results = [
            ("read_if_exists_sync", path.read_if_exists_sync().map(drop)),
            (
                "read_to_string_if_exists_sync",
                path.read_to_string_if_exists_sync().map(drop),
            ),
            ("metadata_if_exists_sync", path.metadata_if_exists_sync().map(drop)),
            (
                "symlink_metadata_if_exists_sync",
                path.symlink_metadata_if_exists_sync().map(drop),
            ),
            ("read_dir_if_exists_sync", path.read_dir_if_exists_sync().map(drop)),
            (
                "remove_file_if_exists_sync",
                path.remove_file_if_exists_sync().map(drop),
            ),
        ];

        for (method, result) in results {
            assert_eq!(result.map_err(|error| error.kind()), Err(expected), "{method}");
        }
    }

    Ok(())
}

#[test]
fn touch_sync_creates_missing_file_without_creating_parents() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let file = path!(&temp_dir) / "touched.txt";

    file.touch_sync()?;

    assert!(file.is_file_sync()?);
    assert_eq!(file.metadata_sync()?.len(), 0);
    assert_eq!(
        (path!(&temp_dir) / "missing" / "touched.txt")
            .touch_sync()
            .map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound)
    );

    Ok(())
}

#[test]
fn touch_sync_updates_mtime_without_truncating() -> io::Result<()> {
    use std::{
        fs::File,
        time::SystemTime,
    };

    let temp_file = NamedTempFile::new()?;
    let path = path!(&temp_file);
    path.write_sync(b"preserved")?;
    File::options()
        .write(true)
        .open(&path)?
        .set_modified(SystemTime::UNIX_EPOCH)?;

    path.touch_sync()?;

    assert!(path.metadata_sync()?.modified()? > SystemTime::UNIX_EPOCH);
    assert_eq!(path.read_sync()?, b"preserved");
    Ok(())
}

#[cfg(unix)]
#[test]
fn touch_sync_updates_directories_and_read_only_files() -> io::Result<()> {
    use std::{
        fs::File,
        time::SystemTime,
    };

    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir) / "dir";
    directory.create_dir_sync()?;
    let read_only = path!(&temp_dir) / "read-only";
    read_only.write_sync(b"preserved")?;

    for path in [&directory, &read_only] {
        File::open(path)?.set_modified(SystemTime::UNIX_EPOCH)?;
    }

    read_only.chmod_sync(0o400)?;

    for path in [&directory, &read_only] {
        path.touch_sync()?;
        assert!(path.metadata_sync()?.modified()? > SystemTime::UNIX_EPOCH);
    }

    assert_eq!(read_only.read_sync()?, b"preserved");
    Ok(())
}

#[test]
fn touch_sync_preserves_concurrently_written_content() -> io::Result<()> {
    let directory = tempdir()?;
    for index in 0..32 {
        let file = path!(&directory) / format!("touch-{index}.txt");
        let barrier = Barrier::new(5);

        thread::scope(|scope| -> io::Result<()> {
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        file.touch_sync()
                    })
                })
                .collect();

            barrier.wait();
            let write_result = fs::write(&file, b"preserved content");
            for handle in handles {
                handle.join().expect("touch worker panicked")?;
            }

            write_result
        })?;

        assert_eq!(fs::read(&file)?, b"preserved content");
    }

    Ok(())
}

#[cfg(unix)]
#[test]
fn touch_sync_creates_target_of_dangling_symlink() -> io::Result<()> {
    let directory = tempdir()?;
    let target = path!(&directory) / "target.txt";
    let link = path!(&directory) / "link.txt";
    link.symlink_to_sync(&target)?;

    link.touch_sync()?;

    assert!(link.is_symlink_sync()?);
    assert!(target.is_file_sync()?);
    Ok(())
}

#[test]
fn empty_dir_sync_creates_missing_directory_with_parents() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let path = path!(&temp_dir) / "missing" / "nested";

    path.empty_dir_sync()?;

    assert!(path.is_dir_sync()?);
    assert_eq!(path.read_dir_names_lossy_sync()?.len(), 0);
    Ok(())
}

#[test]
fn empty_dir_sync_removes_contents_but_keeps_directory() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir) / "target";
    fs::create_dir_all(&directory / "subdir" / "deep")?;
    fs::write(&directory / "file.txt", "content")?;
    fs::write(&directory / "subdir" / "deep" / "nested.txt", "nested")?;

    directory.empty_dir_sync()?;

    assert!(directory.is_dir_sync()?);
    assert_eq!(directory.read_dir_names_lossy_sync()?.len(), 0);
    Ok(())
}

#[cfg(unix)]
#[test]
fn empty_dir_sync_removes_symlinks_without_removing_targets() -> io::Result<()> {
    let directory = tempdir()?;
    let external = tempdir()?;
    let target_file = path!(&external) / "keep.txt";
    let target_dir = path!(&external) / "keep-dir";
    let nested_file = &target_dir / "keep.txt";
    fs::write(&target_file, b"preserved")?;
    fs::create_dir(&target_dir)?;
    fs::write(&nested_file, b"nested content")?;

    (path!(&directory) / "file-link").symlink_to_sync(&target_file)?;
    (path!(&directory) / "dir-link").symlink_to_sync(&target_dir)?;
    (path!(&directory) / "dangling-link").symlink_to_sync(path!(&external) / "missing")?;

    let path = path!(&directory);
    path.empty_dir_sync()?;

    assert_eq!(path.read_dir_paths_sync()?.len(), 0);
    assert_eq!(fs::read(&target_file)?, b"preserved");
    assert_eq!(fs::read(&nested_file)?, b"nested content");

    let self_link = &path / "self-link";
    self_link.symlink_to_sync(&target_dir)?;
    self_link.empty_dir_sync()?;

    assert!(self_link.is_symlink_sync()?);
    assert_eq!(target_dir.read_dir_paths_sync()?.len(), 0);
    Ok(())
}

#[cfg(windows)]
#[test]
#[ignore = "requires Windows authorization to create symlinks"]
fn empty_dir_sync_removes_windows_directory_symlinks() -> io::Result<()> {
    use std::os::windows::fs::{
        symlink_dir,
        symlink_file,
    };

    let directory = tempdir()?;
    let external = tempdir()?;
    let target_file = path!(&external) / "keep.txt";
    let target_dir = path!(&external) / "keep-dir";
    let nested_file = &target_dir / "keep.txt";
    fs::write(&target_file, b"preserved")?;
    fs::create_dir(&target_dir)?;
    fs::write(&nested_file, b"nested content")?;

    symlink_dir(
        path!(&external) / "missing-dir",
        path!(&directory) / "dangling-dir-link",
    )?;

    symlink_dir(&target_dir, path!(&directory) / "dir-link")?;
    symlink_file(&target_file, path!(&directory) / "file-link")?;

    let path = path!(&directory);
    path.empty_dir_sync()?;

    assert_eq!(path.read_dir_paths_sync()?.len(), 0);
    assert_eq!(fs::read(&target_file)?, b"preserved");
    assert_eq!(fs::read(&nested_file)?, b"nested content");
    Ok(())
}

#[test]
fn create_parent_dir_all_sync_handles_nested_and_parentless_paths() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let file = path!(&temp_dir) / "nested" / "parent" / "file.txt";

    file.create_parent_dir_all_sync()?;
    file.create_parent_dir_all_sync()?;

    assert!(file.parent().expect("expected a parent").is_dir_sync()?);
    assert!(!file.try_exists_sync()?);
    path!("").create_parent_dir_all_sync()
}

#[test]
fn write_atomic_sync_replaces_existing_file_and_leaves_no_temporary_file() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let path = path!(&temp_dir) / "config.json";
    path.write_sync(b"old")?;
    let old_file = fs::File::open(&path)?;

    path.write_atomic_sync(b"new")?;

    assert_eq!(path.read_sync()?, b"new");
    assert_eq!(io::read_to_string(old_file)?, "old");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["config.json"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_with_mode_sync_sets_the_exact_mode_on_new_and_replaced_files() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let path = path!(&temp_dir) / "config";

    path.write_atomic_with_mode_sync(b"new", 0o452)?;
    assert_eq!(path.read_sync()?, b"new");
    assert_eq!(path.metadata_sync()?.permissions().mode() & 0o777, 0o452);

    path.write_atomic_with_mode_sync(b"newer", 0o400)?;
    assert_eq!(path.read_sync()?, b"newer");
    assert_eq!(path.metadata_sync()?.permissions().mode() & 0o777, 0o400);

    path.write_atomic_with_mode_sync(b"setuid", 0o4755)?;
    assert_eq!(path.metadata_sync()?.permissions().mode() & 0o7777, 0o4755);
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["config"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn create_dir_all_with_mode_sync_sets_the_exact_mode_only_on_created_directories() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let existing = path!(&temp_dir) / "existing";
    existing.create_dir_sync()?;
    existing.chmod_sync(0o700)?;
    let leaf = &existing / "a" / "b";

    leaf.create_dir_all_with_mode_sync(0o773)?;
    leaf.create_dir_all_with_mode_sync(0o700)?;

    assert_eq!(existing.metadata_sync()?.permissions().mode() & 0o777, 0o700);
    assert_eq!((&existing / "a").metadata_sync()?.permissions().mode() & 0o777, 0o773);
    assert_eq!(leaf.metadata_sync()?.permissions().mode() & 0o777, 0o773);
    Ok(())
}

#[cfg(unix)]
#[test]
fn concurrent_create_dir_all_with_mode_sync_calls_all_succeed() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    for index in 0..32 {
        let leaf = path!(&temp_dir) / index.to_string() / "a" / "b";
        let barrier = Barrier::new(4);
        thread::scope(|scope| {
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        leaf.create_dir_all_with_mode_sync(0o751)
                    })
                })
                .collect();

            handles
                .into_iter()
                .try_for_each(|handle| handle.join().expect("create_dir_all worker panicked"))
        })?;

        assert_eq!(leaf.metadata_sync()?.permissions().mode() & 0o777, 0o751);
    }

    Ok(())
}

#[cfg(unix)]
#[test]
fn create_dir_all_with_mode_sync_accepts_an_empty_path_but_rejects_a_file() -> io::Result<()> {
    let file = NamedTempFile::new()?;

    StdPath::new("").create_dir_all_with_mode_sync(0o751)?;
    assert_eq!(
        file.path()
            .create_dir_all_with_mode_sync(0o751)
            .map_err(|error| error.kind()),
        Err(io::ErrorKind::AlreadyExists)
    );

    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_sync_inherits_access_bits_without_setuid() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let path = path!(&temp_dir) / "config.json";
    path.write_sync(b"old")?;
    path.chmod_sync(0o4751)?;

    path.write_atomic_sync(b"new")?;
    assert_eq!(path.metadata_sync()?.permissions().mode() & 0o7777, 0o751);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_sync_accepts_long_file_names() -> io::Result<()> {
    use std::os::fd::AsRawFd;

    const LONG_NAME_LEN: usize = 255;

    let temp_dir = tempdir()?;
    let directory = fs::File::open(temp_dir.path())?;
    // SAFETY: `directory` keeps its descriptor open during the call.
    let limit = unsafe { libc::fpathconf(directory.as_raw_fd(), libc::_PC_NAME_MAX) };
    // A filesystem can report no finite limit.
    let name_len = usize::try_from(limit).map_or(LONG_NAME_LEN, |limit| limit.min(LONG_NAME_LEN));
    let path = path!(&temp_dir) / "a".repeat(name_len);

    path.write_atomic_sync(b"long name")?;

    assert_eq!(path.read_sync()?, b"long name");
    Ok(())
}

#[test]
fn atomic_writes_reject_paths_without_file_name() {
    for path in ["/", "", "..", "a/.."] {
        let path = path!(path);
        assert_eq!(
            path.write_atomic_sync(b"data").map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "{path}"
        );

        assert_eq!(
            path.atomic_writer_sync().map(drop).map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "{path}"
        );
    }
}

#[test]
fn concurrent_atomic_writes_publish_one_complete_content() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";
    let contents: Vec<_> = (b'a'..=b'h').map(|byte| vec![byte; 64 * 1024]).collect();
    let barrier = &Barrier::new(contents.len());
    let dest = &dest;

    thread::scope(|scope| {
        let handles: Vec<_> = contents
            .iter()
            .map(|content| {
                scope.spawn(move || {
                    barrier.wait();
                    dest.write_atomic_sync(content)
                })
            })
            .collect();

        handles
            .into_iter()
            .try_for_each(|handle| handle.join().expect("atomic write worker panicked"))
    })?;

    assert!(contents.contains(&dest.read_sync()?));
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

#[test]
fn persist_to_sync_replaces_destination_and_consumes_source() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let src = path!(&temp_dir) / "prepared.tmp";
    let dest = path!(&temp_dir) / "dest.txt";
    src.write_sync(b"new")?;
    dest.write_sync(b"old")?;

    let persisted = src.persist_to_sync(&dest)?;

    assert_eq!(persisted, dest);
    assert!(!src.try_exists_sync()?);
    assert_eq!(dest.read_sync()?, b"new");
    Ok(())
}

#[test]
fn write_json_pretty_sync_writes_pretty_json() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let file = path!(&temp_dir) / "data.json";
    let values: &[i32] = &[1, 2, 3];

    file.write_json_pretty_sync(values)?;

    assert_eq!(file.read_sync()?, b"[\n  1,\n  2,\n  3\n]");
    assert_eq!(file.read_json_sync::<Vec<i32>>()?, values);
    Ok(())
}

#[test]
fn read_json_sync_wraps_missing_file_as_io_error() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let missing = path!(&temp_dir) / "missing.json";

    let error = missing
        .read_json_sync::<serde_json::Value>()
        .expect_err("expected missing file error");

    assert_eq!(error.io_error_kind(), Some(io::ErrorKind::NotFound));
    Ok(())
}

#[test]
fn json_writers_sync_wrap_missing_parent_as_io_error() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let missing = path!(&temp_dir) / "missing";
    let file = &missing / "data.json";

    for result in [
        file.write_json_pretty_sync(&[1, 2, 3]),
        file.write_json_pretty_atomic_sync(&[1, 2, 3]),
    ] {
        let error = result.expect_err("expected missing parent error");
        assert_eq!(error.io_error_kind(), Some(io::ErrorKind::NotFound));
    }

    assert!(!missing.try_exists_sync()?);
    Ok(())
}

#[test]
fn json_writers_preserve_existing_contents_on_serialization_error() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "data.json";
    file.write_sync(b"old")?;
    let non_string_keys = std::collections::BTreeMap::from([([1, 2], 3)]);

    for result in [
        file.write_json_pretty_sync(&non_string_keys),
        file.write_json_pretty_atomic_sync(&non_string_keys),
    ] {
        let error = result.expect_err("JSON object keys cannot be arrays");
        assert_eq!(error.classify(), serde_json::error::Category::Syntax);
    }

    assert_eq!(file.read_sync()?, b"old");
    assert_eq!(path!(&directory).read_dir_names_lossy_sync()?, ["data.json"]);
    Ok(())
}

#[test]
fn read_dir_helpers_collect_all_entries() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir);
    fs::write(&directory / "a.txt", "")?;
    fs::write(&directory / "b.txt", "")?;
    fs::create_dir(&directory / "subdir")?;

    let mut names = directory.read_dir_names_lossy_sync()?;
    names.sort();
    assert_eq!(names, ["a.txt", "b.txt", "subdir"]);

    let mut paths = directory.read_dir_paths_sync()?;
    paths.sort();
    assert_eq!(
        paths,
        [&directory / "a.txt", &directory / "b.txt", &directory / "subdir"]
    );

    let mut entries = directory.read_dir_entries_sync()?;
    entries.sort_by_key(PathEntry::file_name);
    assert_eq!(entries.iter().map(PathEntry::path).collect::<Vec<_>>(), paths);

    Ok(())
}

// Other Unix filesystems (APFS) refuse names that are not valid UTF-8.
#[cfg(target_os = "linux")]
#[test]
fn read_dir_names_lossy_sync_replaces_invalid_utf8() -> io::Result<()> {
    use std::os::unix::ffi::OsStrExt;

    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir);
    let name = OsStr::from_bytes(b"bad-\xff-name");
    (&directory / name).write_sync(b"")?;

    assert_eq!(directory.read_dir_names_lossy_sync()?, ["bad-\u{fffd}-name"]);
    assert_eq!(directory.read_dir_paths_sync()?, [&directory / name]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_sync_replaces_symlink_and_creates_files_like_fs_write() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let target = path!(&temp_dir) / "target.txt";
    let link = path!(&temp_dir) / "link.txt";
    fs::write(&target, b"old")?;
    let default_permissions = target.metadata_sync()?.permissions();
    target.chmod_sync(0o751)?;
    link.symlink_to_sync(&target)?;

    link.write_atomic_sync(b"new")?;
    assert!(!link.is_symlink_sync()?);
    assert_eq!(link.read_sync()?, b"new");
    assert_eq!(link.metadata_sync()?.permissions(), default_permissions);
    assert_eq!(target.read_sync()?, b"old");

    let fresh = path!(&temp_dir) / "fresh.txt";
    fresh.write_atomic_sync(b"x")?;
    assert_eq!(fresh.metadata_sync()?.permissions(), default_permissions);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_sync_replaces_a_self_referencing_symlink() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";
    dest.symlink_to_sync("dest")?;

    dest.write_atomic_sync(b"new")?;

    assert!(!dest.is_symlink_sync()?);
    assert_eq!(dest.read_sync()?, b"new");
    Ok(())
}

#[cfg(unix)]
#[test]
fn persist_to_sync_rejects_a_symlink_or_directory_source() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let data = path!(&temp_dir) / "data";
    data.write_sync(b"new")?;
    let source = path!(&temp_dir) / "staged";
    source.symlink_to_sync("data")?;
    let dest = path!(&temp_dir) / "dest";
    dest.write_sync(b"old")?;

    for input in [&source, &path!(&temp_dir)] {
        assert_eq!(
            input.persist_to_sync(&dest).map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "{input}"
        );
    }

    assert!(source.is_symlink_sync()?);
    assert_eq!(dest.read_sync()?, b"old");
    Ok(())
}

#[cfg(unix)]
#[test]
#[ignore = "requires a user without privileges that bypass directory permissions"]
fn write_atomic_sync_fails_before_replacing_when_parent_is_unreadable() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let parent = path!(&temp_dir) / "dir";
    parent.create_dir_sync()?;
    let dest = &parent / "dest";
    dest.write_sync(b"old")?;
    parent.chmod_sync(0o300)?;
    let open_result = fs::File::open(&parent);
    let result = dest.write_atomic_sync(b"new");
    parent.chmod_sync(0o700)?;

    assert_eq!(
        open_result.map(drop).map_err(|error| error.kind()),
        Err(io::ErrorKind::PermissionDenied),
        "the test must run without privileges that bypass directory permissions"
    );

    assert_eq!(
        result.map_err(|error| error.kind()),
        Err(io::ErrorKind::PermissionDenied)
    );

    assert_eq!(dest.read_sync()?, b"old");
    assert_eq!(parent.read_dir_names_lossy_sync()?, ["dest"]);

    Ok(())
}

#[test]
fn failed_replace_keeps_destination_and_cleans_up() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir);
    let dest = &directory / "dest";
    dest.create_dir_sync()?;
    let marker = &dest / "keep";
    marker.write_sync(b"old")?;
    let source = &directory / "source";
    source.write_sync(b"new")?;

    let expected = fs::rename(&source, &dest)
        .expect_err("cannot replace a directory with a file")
        .kind();

    assert_eq!(
        dest.write_atomic_sync(b"new").map_err(|error| error.kind()),
        Err(expected)
    );

    assert_eq!(
        source.persist_to_sync(&dest).map_err(|error| error.kind()),
        Err(expected)
    );

    assert_eq!(source.read_sync()?, b"new");
    assert_eq!(marker.read_sync()?, b"old");
    let mut names = directory.read_dir_names_lossy_sync()?;
    names.sort();
    assert_eq!(names, ["dest", "source"]);
    Ok(())
}

#[cfg(windows)]
#[test]
fn write_atomic_sync_gives_up_after_retrying_a_destination_without_delete_sharing() -> io::Result<()> {
    use std::{
        os::windows::fs::OpenOptionsExt,
        time::Duration,
    };

    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED,
        ERROR_SHARING_VIOLATION,
    };

    // FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE.
    const SHARE_READ_WRITE: u32 = 0x1 | 0x2;

    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";
    dest.write_sync(b"old")?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_WRITE)
        .open(&dest)?;

    let started = std::time::Instant::now();
    let error = dest
        .write_atomic_sync(b"new")
        .expect_err("open reader prevented replacement");

    std::assert_matches!(
        error.raw_os_error().and_then(|code| u32::try_from(code).ok()),
        Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION)
    );

    assert!(started.elapsed() >= Duration::from_millis(900));
    drop(lock);

    assert_eq!(dest.read_sync()?, b"old");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["dest"]);
    dest.write_atomic_sync(b"new")?;
    assert_eq!(dest.read_sync()?, b"new");
    Ok(())
}

#[test]
fn atomic_writer_publishes_streamed_contents_only_on_commit() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";
    dest.write_sync(b"old")?;

    let mut writer = dest.atomic_writer_sync()?;
    io::copy(&mut &b"streamed"[..], &mut writer)?;
    assert_eq!(dest.read_sync()?, b"old");
    writer.commit()?;

    assert_eq!(dest.read_sync()?, b"streamed");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

#[test]
fn atomic_writer_accepts_contents_written_by_path() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";

    let writer = dest.atomic_writer_sync()?;
    assert_eq!(writer.path().parent(), dest.parent());
    writer.path().write_sync(b"external")?;
    writer.commit()?;

    assert_eq!(dest.read_sync()?, b"external");
    Ok(())
}

#[test]
fn atomic_writer_dropped_without_commit_keeps_destination() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";
    dest.write_sync(b"old")?;

    let mut writer = dest.atomic_writer_sync()?;
    writer.write_all(b"abandoned")?;
    drop(writer);

    assert_eq!(dest.read_sync()?, b"old");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

#[test]
fn atomic_writer_commit_noclobber_refuses_existing_destination() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "dest";

    let mut writer = dest.atomic_writer_sync()?;
    writer.write_all(b"first")?;
    writer.commit_noclobber()?;
    assert_eq!(dest.read_sync()?, b"first");

    let mut writer = dest.atomic_writer_sync()?;
    writer.write_all(b"second")?;
    assert_eq!(
        writer.commit_noclobber().map_err(|error| error.kind()),
        Err(io::ErrorKind::AlreadyExists)
    );

    assert_eq!(dest.read_sync()?, b"first");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

#[test]
fn write_json_pretty_atomic_sync_replaces_existing_file_with_pretty_json() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let path = path!(&temp_dir) / "config.json";
    path.write_sync(b"old")?;
    let old_file = fs::File::open(&path)?;
    let values: &[i32] = &[1, 2, 3];

    path.write_json_pretty_atomic_sync(values)?;

    assert_eq!(path.read_sync()?, b"[\n  1,\n  2,\n  3\n]");
    assert_eq!(io::read_to_string(old_file)?, "old");
    assert_eq!(path!(&temp_dir).read_dir_names_lossy_sync()?, ["config.json"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn atomic_writer_keeps_temp_writable_by_path_and_applies_read_only_mode_at_commit() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "secret";
    dest.write_sync(b"old")?;
    dest.chmod_sync(0o400)?;

    let writer = dest.atomic_writer_sync()?;
    writer.path().write_sync(b"new")?;
    writer.commit()?;

    assert_eq!(dest.read_sync()?, b"new");
    assert_eq!(dest.metadata_sync()?.permissions().mode() & 0o777, 0o400);
    Ok(())
}

#[cfg(unix)]
#[test]
fn atomic_writer_with_mode_keeps_temp_writable_by_path_and_applies_mode_at_commit() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "secret";
    dest.write_sync(b"old")?;
    dest.chmod_sync(0o644)?;

    let writer = dest.atomic_writer_with_mode_sync(0o4500)?;
    assert_eq!(writer.path().metadata_sync()?.permissions().mode() & 0o077, 0);
    writer.path().write_sync(b"new")?;
    writer.commit()?;

    assert_eq!(dest.read_sync()?, b"new");
    assert_eq!(dest.metadata_sync()?.permissions().mode() & 0o7777, 0o4500);
    Ok(())
}

#[test]
fn remove_stale_atomic_writes_sync_removes_only_unused_temporary_files() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dir = path!(&temp_dir);
    let orphans = [".pathkit-0-0-0.tmp", ".pathkit-ffffffff-ffffffff-ffffffffffffffff.tmp"];
    for name in orphans {
        (&dir / name).write_sync(b"orphan")?;
    }

    let unrelated = [
        ".pathkit-1-2.tmp",
        ".pathkit-1-2-3.tmp.bak",
        ".pathkit-g-2-3.tmp",
        ".pathkit-A-2-3.tmp",
        ".pathkit-1--3.tmp",
        ".pathkit-1-2-3-4.tmp",
        ".pathkit-123456789-2-3.tmp",
        ".pathkit-1-123456789-3.tmp",
        ".pathkit-1-2-123456789abcdef01.tmp",
    ];

    for name in unrelated {
        (&dir / name).write_sync(b"keep")?;
    }

    (&dir / ".pathkit-4-5-6.tmp").create_dir_sync()?;
    let writer = (&dir / "dest").atomic_writer_sync()?;
    let staged = writer.path().clone();

    assert_eq!(dir.remove_stale_atomic_writes_sync()?, orphans.len());
    for name in orphans {
        assert!(!(&dir / name).try_exists_sync()?, "{name}");
    }

    assert!(staged.is_file_sync()?);
    assert!((&dir / ".pathkit-4-5-6.tmp").is_dir_sync()?);
    for name in unrelated {
        assert_eq!((&dir / name).read_sync()?, b"keep", "{name}");
    }

    writer.commit()?;
    assert_eq!((&dir / "dest").read_sync()?, b"");

    staged.write_sync(b"interrupted")?;
    assert_eq!(dir.remove_stale_atomic_writes_sync()?, 1);
    assert!(!staged.try_exists_sync()?);
    Ok(())
}

#[test]
fn temporary_file_names_are_rejected_as_destinations() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / ".pathkit-1-2-3.tmp";
    let source = path!(&temp_dir) / "source";
    source.write_sync(b"x")?;

    assert_eq!(
        dest.write_atomic_sync(b"x").map_err(|error| error.kind()),
        Err(io::ErrorKind::InvalidInput)
    );

    assert_eq!(
        source.persist_to_sync(&dest).map_err(|error| error.kind()),
        Err(io::ErrorKind::InvalidInput)
    );

    #[cfg(windows)]
    assert_eq!(
        (path!(&temp_dir) / ".pathkit-1-2-3.tmp. ")
            .write_atomic_sync(b"x")
            .map_err(|error| error.kind()),
        Err(io::ErrorKind::InvalidInput)
    );

    assert_eq!(source.read_sync()?, b"x");
    assert!(!dest.try_exists_sync()?);
    Ok(())
}

#[cfg(unix)]
#[test]
fn atomic_writer_keeps_mode_set_by_the_caller() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempdir()?;
    let dest = path!(&temp_dir) / "config";
    dest.write_sync(b"old")?;
    dest.chmod_sync(0o644)?;

    let writer = dest.atomic_writer_sync()?;
    writer.path().chmod_sync(0o640)?;
    writer.commit()?;

    assert_eq!(dest.metadata_sync()?.permissions().mode() & 0o777, 0o640);
    Ok(())
}

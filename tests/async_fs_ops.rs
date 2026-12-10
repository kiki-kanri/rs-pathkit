#![cfg(feature = "async-fs-ops")]

use std::io;

use pathkit::{
    Path,
    async_fs_ops::{
        AsyncFsOps,
        AsyncPathEntry,
        AsyncReadDir,
    },
    path,
    sync_fs_ops::SyncFsOps,
};
use tempfile::tempdir;

const _: fn() = || {
    fn auto_traits<T: Send + Sync + Unpin>() {}

    fn fs_ops<T: AsyncFsOps + ?Sized>() {}

    fn entry<T: From<tokio::fs::DirEntry>>() {}

    auto_traits::<AsyncPathEntry>();
    auto_traits::<AsyncReadDir>();
    fs_ops::<Path>();
    fs_ops::<std::path::Path>();
    entry::<AsyncPathEntry>();
};

#[tokio::test]
async fn write_atomic_creates_then_replaces_a_file_with_empty_contents() -> io::Result<()> {
    let directory = tempdir()?;
    let file = directory.path().join("file.txt");
    let path = file.as_path();
    path.write_atomic(b"content").await?;
    let old_file = std::fs::File::open(path)?;

    path.write_atomic([]).await?;
    assert!(AsyncFsOps::is_file(path).await?);
    assert_eq!(path.read_to_string().await?, "");
    assert_eq!(io::read_to_string(old_file)?, "content");
    Ok(())
}

#[tokio::test]
async fn rename_to_moves_file_and_returns_destination() -> io::Result<()> {
    let directory = tempdir()?;
    let source = path!(&directory) / "source.txt";
    let renamed = path!(&directory) / "renamed.txt";
    source.write(b"hello").await?;

    assert_eq!(source.rename_to(&renamed).await?, renamed);
    assert!(!source.try_exists().await?);
    assert_eq!(renamed.read().await?, b"hello");
    Ok(())
}

#[tokio::test]
async fn read_dir_helpers_collect_all_entries() -> io::Result<()> {
    let temp_dir = tempdir()?;
    let directory = path!(&temp_dir);
    let file = &directory / "file.txt";
    let subdir = &directory / "subdir";
    file.write(b"content").await?;
    subdir.create_dir().await?;

    let mut names = directory.read_dir_names_lossy().await?;
    names.sort();
    assert_eq!(names, ["file.txt", "subdir"]);

    let mut paths = directory.read_dir_paths().await?;
    paths.sort();
    assert_eq!(paths, [file, subdir]);

    let mut entry_paths: Vec<_> = directory
        .read_dir_entries()
        .await?
        .iter()
        .map(AsyncPathEntry::path)
        .collect();

    entry_paths.sort();
    assert_eq!(entry_paths, paths);

    let missing = &directory / "missing";
    assert_eq!(
        missing.read_dir().await.expect_err("missing directory").kind(),
        io::ErrorKind::NotFound
    );

    assert!(missing.read_dir_if_exists().await?.is_none());
    for mut read_dir in [
        directory.read_dir().await?,
        directory.read_dir_if_exists().await?.expect("existing directory"),
    ] {
        let mut streamed_paths = Vec::new();
        while let Some(entry) = read_dir.next_entry().await? {
            streamed_paths.push(entry.path());
        }

        streamed_paths.sort();
        assert_eq!(streamed_paths, paths);
    }

    Ok(())
}

#[tokio::test]
async fn persist_to_replaces_destination() -> io::Result<()> {
    let directory = tempdir()?;
    let source = path!(&directory) / "prepared.tmp";
    let dest = path!(&directory) / "dest.txt";
    source.write(b"new").await?;
    dest.write(b"old").await?;

    assert_eq!(source.persist_to(&dest).await?, dest);

    assert!(!source.try_exists().await?);
    assert_eq!(dest.read().await?, b"new");
    Ok(())
}

#[tokio::test]
async fn write_atomic_with_prepare_panic_surfaces_as_io_error_and_temporary_file_removed() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "config.json";
    file.write(b"old").await?;

    let error = file
        .write_atomic_with(b"new", |_| panic!("prepare panicked"))
        .await
        .expect_err("expected the prepare panic to surface as an I/O error");

    assert_eq!(error.kind(), io::ErrorKind::Other);
    assert_eq!(file.read().await?, b"old");
    assert_eq!(path!(&directory).read_dir_names_lossy().await?, ["config.json"]);
    Ok(())
}

#[tokio::test]
async fn if_exists_methods_map_only_a_missing_path_to_none_or_false() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "file.txt";

    assert!(file.read_if_exists().await?.is_none());
    assert!(file.read_to_string_if_exists().await?.is_none());
    assert!(file.metadata_if_exists().await?.is_none());
    assert!(file.symlink_metadata_if_exists().await?.is_none());
    assert!(!file.remove_file_if_exists().await?);

    file.write(b"content").await?;
    assert_eq!(file.read_if_exists().await?.as_deref(), Some(b"content".as_slice()));
    assert_eq!(file.read_to_string_if_exists().await?.as_deref(), Some("content"));
    assert_eq!(file.metadata_if_exists().await?.map(|metadata| metadata.len()), Some(7));
    assert_eq!(
        file.symlink_metadata_if_exists().await?.map(|metadata| metadata.len()),
        Some(7)
    );

    assert!(file.remove_file_if_exists().await?);
    assert!(!file.try_exists().await?);
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn symlink_metadata_if_exists_returns_some_for_dangling_symlink() -> io::Result<()> {
    let directory = tempdir()?;
    let link = path!(&directory) / "link";
    link.symlink_to(path!(&directory) / "missing").await?;

    assert!(link.is_symlink().await?);
    assert_eq!(
        AsyncFsOps::is_file(link.as_path()).await.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound)
    );

    assert!(link.metadata_if_exists().await?.is_none());
    assert!(
        link.symlink_metadata_if_exists()
            .await?
            .is_some_and(|metadata| metadata.file_type().is_symlink())
    );

    assert!(link.remove_file_if_exists().await?);
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn if_exists_methods_propagate_errors_other_than_not_found() -> io::Result<()> {
    let directory = tempdir()?;
    let blocker = path!(&directory) / "blocker";
    blocker.write(b"file").await?;
    let child = &blocker / "child";

    let results = [
        ("read_if_exists", child.read_if_exists().await.map(drop)),
        (
            "read_to_string_if_exists",
            child.read_to_string_if_exists().await.map(drop),
        ),
        ("metadata_if_exists", child.metadata_if_exists().await.map(drop)),
        (
            "symlink_metadata_if_exists",
            child.symlink_metadata_if_exists().await.map(drop),
        ),
        ("remove_file_if_exists", child.remove_file_if_exists().await.map(drop)),
        ("read_dir_if_exists", child.read_dir_if_exists().await.map(drop)),
    ];

    for (method, result) in results {
        assert_eq!(
            result.map_err(|error| error.kind()),
            Err(io::ErrorKind::NotADirectory),
            "{method}"
        );
    }

    Ok(())
}

#[tokio::test]
async fn write_json_pretty_writes_pretty_json() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "data.json";
    let values: &[i32] = &[1, 2, 3];

    file.write_json_pretty(values).await?;

    assert_eq!(file.read().await?, b"[\n  1,\n  2,\n  3\n]");
    assert_eq!(file.read_json::<Vec<i32>>().await?, values);
    Ok(())
}

#[tokio::test]
async fn read_json_missing_file_returns_wrapped_io_error() -> io::Result<()> {
    let directory = tempdir()?;
    let missing = path!(&directory) / "missing.json";

    let error = missing
        .read_json::<serde_json::Value>()
        .await
        .expect_err("expected a missing file error");

    assert_eq!(error.io_error_kind(), Some(io::ErrorKind::NotFound));
    Ok(())
}

#[tokio::test]
async fn json_writers_wrap_missing_parent_as_io_error() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "missing" / "data.json";

    for result in [
        file.write_json_pretty(&[1, 2, 3]).await,
        file.write_json_pretty_atomic(&[1, 2, 3]).await,
    ] {
        let error = result.expect_err("expected a missing parent error");
        assert_eq!(error.io_error_kind(), Some(io::ErrorKind::NotFound));
    }

    Ok(())
}

#[tokio::test]
async fn json_writers_preserve_existing_contents_on_serialization_error() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "data.json";
    file.write(b"old").await?;
    let non_string_keys = std::collections::BTreeMap::from([([1, 2], 3)]);

    for result in [
        file.write_json_pretty(&non_string_keys).await,
        file.write_json_pretty_atomic(&non_string_keys).await,
    ] {
        let error = result.expect_err("JSON object keys cannot be arrays");
        assert_eq!(error.classify(), serde_json::error::Category::Syntax);
    }

    assert_eq!(file.read().await?, b"old");
    assert_eq!(path!(&directory).read_dir_names_lossy().await?, ["data.json"]);
    Ok(())
}

#[tokio::test]
async fn create_parent_dir_all_handles_nested_and_parentless_paths() -> io::Result<()> {
    let directory = tempdir()?;
    let file = path!(&directory) / "nested" / "parent" / "file.txt";

    file.create_parent_dir_all().await?;
    file.create_parent_dir_all().await?;

    assert!((path!(&directory) / "nested" / "parent").is_dir().await?);
    assert!(!file.try_exists().await?);
    path!("").create_parent_dir_all().await
}

#[tokio::test]
async fn link_methods_use_the_receiver_as_the_new_link() -> io::Result<()> {
    let directory = tempdir()?;
    let target = path!(&directory) / "target";
    let hard = path!(&directory) / "hard";
    target.write(b"first").await?;

    hard.hard_link_to(&target).await?;
    hard.write(b"second").await?;
    assert_eq!(target.read().await?, b"second");

    #[cfg(unix)]
    {
        let soft = path!(&directory) / "soft";
        soft.symlink_to("target").await?;
        assert_eq!(soft.read_link().await?, path!("target"));
        assert_eq!(soft.read().await?, b"second");
    }

    Ok(())
}

#[test]
fn dropping_an_in_flight_atomic_write_still_publishes_it() -> io::Result<()> {
    use std::{
        thread,
        time::Duration,
    };

    let directory = tempdir()?;
    let dest = path!(&directory) / "dest";
    dest.write_sync(b"old")?;
    let runtime = tokio::runtime::Builder::new_current_thread().build()?;

    runtime.block_on(async {
        let runtime_thread = thread::current().id();
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (resume_tx, resume_rx) = std::sync::mpsc::channel();
        let mut operation = dest.write_atomic_with(b"new", move |_| {
            assert_ne!(
                thread::current().id(),
                runtime_thread,
                "prepare blocked the runtime thread"
            );

            started_tx.send(()).map_err(io::Error::other)?;
            resume_rx.recv().map_err(io::Error::other)
        });

        let started = tokio::task::spawn_blocking(move || started_rx.recv_timeout(Duration::from_secs(30)));
        tokio::select! {
            result = &mut operation => panic!("atomic write completed before prepare was released: {result:?}"),
            result = started => result.expect("start task panicked").expect("expected prepare to start"),
        }

        drop(operation);
        resume_tx.send(()).expect("expected the prepare callback to resume");
    });

    // Dropping the runtime waits for the blocking task to finish.
    drop(runtime);
    assert_eq!(dest.read_sync()?, b"new");
    assert_eq!(path!(&directory).read_dir_names_lossy_sync()?, ["dest"]);
    Ok(())
}

#[tokio::test]
async fn write_json_pretty_atomic_replaces_existing_file_with_pretty_json() -> io::Result<()> {
    let directory = tempdir()?;
    let path = path!(&directory) / "config.json";
    path.write(b"old").await?;
    let old_file = std::fs::File::open(&path)?;

    path.write_json_pretty_atomic(&[1, 2, 3]).await?;

    assert_eq!(path.read().await?, b"[\n  1,\n  2,\n  3\n]");
    assert_eq!(io::read_to_string(old_file)?, "old");
    assert_eq!(path!(&directory).read_dir_names_lossy().await?, ["config.json"]);
    Ok(())
}

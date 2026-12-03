#[test]
fn advisory_lock_uses_live_ownership_and_records_pid() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.lock");
    let lock = squad_store::room_lock::RoomLock::acquire(&path).unwrap();
    let conflict = squad_store::room_lock::RoomLock::acquire(&path)
        .err()
        .unwrap();
    assert_eq!(
        conflict.to_string(),
        format!(
            "Room main is already open in another squad process (pid {}).",
            std::process::id()
        )
    );
    drop(lock);
    assert!(squad_store::room_lock::RoomLock::acquire(&path).is_ok());
}
#[cfg(unix)]
#[test]
fn dropping_lock_releases_ownership_with_a_duplicated_descriptor() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.lock");
    let lock = squad_store::room_lock::RoomLock::acquire(&path).unwrap();
    let duplicate = lock.file().try_clone().unwrap();
    drop(lock);
    // A concurrent fork can briefly inherit this duplicate before exec closes it.
    let next = squad_store::room_lock::RoomLock::acquire(&path);
    assert!(
        next.is_ok(),
        "the original owner has already dropped its lock"
    );
    drop(duplicate);
}
#[cfg(unix)]
#[test]
fn database_wal_and_lock_are_private_on_creation_and_reopen() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("squad.db");
    let db = squad_store::open(&path).unwrap();
    db.execute_batch("CREATE TABLE private(value TEXT); INSERT INTO private VALUES ('fixture');")
        .unwrap();
    for path in [
        &path,
        &dir.path().join("squad.db-wal"),
        &dir.path().join("squad.db-shm"),
    ] {
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    drop(db);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let _db = squad_store::open(&path).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let lock_path = dir.path().join("main.lock");
    let _lock = squad_store::room_lock::RoomLock::acquire(&lock_path).unwrap();
    assert_eq!(
        std::fs::metadata(lock_path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn locked_room_open_keeps_the_descriptor_for_every_store_clone() {
    let dir = tempfile::tempdir().unwrap();
    let store = squad_store::Store::open_room(dir.path()).unwrap();
    let clone = store.clone();
    drop(store);
    let error = squad_store::Store::open_room(dir.path()).err().unwrap();
    assert_eq!(
        error.to_string(),
        format!(
            "Room main is already open in another squad process (pid {}).",
            std::process::id()
        )
    );
    clone
        .call(|db| {
            assert_eq!(
                db.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))?,
                1
            );
            Ok(())
        })
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(dir.path()).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
}

#[cfg(unix)]
#[test]
fn reopening_repairs_existing_auxiliary_and_lock_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("room.db");
    let db = squad_store::open(&path).unwrap();
    db.execute_batch("CREATE TABLE x(value); INSERT INTO x VALUES (1)")
        .unwrap();
    let files = [
        dir.path().join("room.db-wal"),
        dir.path().join("room.db-shm"),
    ];
    for file in &files {
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o666)).unwrap();
    }
    let _other = squad_store::open(&path).unwrap();
    for file in &files {
        assert_eq!(
            std::fs::metadata(file).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let path = dir.path().join("main.lock");
    std::fs::write(&path, "999999").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    let _lock = squad_store::room_lock::RoomLock::acquire(&path).unwrap();
    assert_eq!(
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[cfg(unix)]
#[test]
fn room_lock_refuses_symlinks_and_fifos_without_touching_the_target() {
    use std::os::unix::fs::{FileTypeExt, PermissionsExt, symlink};
    let root = tempfile::tempdir().unwrap();
    let outside = root.path().join("outside");
    let lock = root.path().join("main.lock");
    std::fs::write(&outside, "protected bytes").unwrap();
    std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o644)).unwrap();
    symlink(&outside, &lock).unwrap();
    assert!(squad_store::room_lock::RoomLock::acquire(&lock).is_err());
    assert!(lock.symlink_metadata().unwrap().file_type().is_symlink());
    assert_eq!(
        std::fs::read_to_string(&outside).unwrap(),
        "protected bytes"
    );
    assert_eq!(
        outside.metadata().unwrap().permissions().mode() & 0o777,
        0o644
    );
    std::fs::remove_file(&lock).unwrap();
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&lock)
            .status()
            .unwrap()
            .success()
    );
    let (send, receive) = std::sync::mpsc::channel();
    let path = lock.clone();
    let worker = std::thread::spawn(move || {
        let _ = send.send(squad_store::room_lock::RoomLock::acquire(&path).map(|_| ()));
    });
    let result = receive
        .recv_timeout(std::time::Duration::from_secs(2))
        .expect("opening a room-lock FIFO must not block");
    assert!(result.is_err());
    worker.join().unwrap();
    assert!(lock.symlink_metadata().unwrap().file_type().is_fifo());
}

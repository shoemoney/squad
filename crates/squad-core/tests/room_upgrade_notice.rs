//! Public room forwarding for the Store owner's durable upgrade facts.
mod room_support;
use room_support::*;
use squad_protocol::*;
use std::path::Path;

fn seed_pending(store: &squad_store::Store, copy: &Path) {
    let bytes = copy.as_os_str().as_encoded_bytes().to_vec();
    store.call(move |db| {
        db.execute("INSERT INTO upgrade_notice_pending(singleton,from_version,to_version,recovery_path,copy_error,created_at) VALUES(1,27,28,?,NULL,'2026-12-04T19:00:00Z')", [bytes])?;
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn pending_room_upgrade_notice_is_fresh_nonconsuming_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let launcher = Launcher::default();
    let (room, _) = open(root.path(), &launcher, OpenMode::Interactive).await;
    assert!(room.pending_upgrade_notice().unwrap().is_none());
    let copy = root.path().join("recovery ü with spaces.db");
    std::fs::write(&copy, b"fixture recovery file").unwrap();
    seed_pending(&store(&launcher), &copy);
    for _ in 0..2 {
        let notice = room.pending_upgrade_notice().unwrap().unwrap();
        assert_eq!((notice.from_version, notice.to_version), (27, 28));
        assert_eq!(notice.created_at, "2026-12-04T19:00:00Z");
        assert_eq!(notice.recovery_copy.as_deref(), Some(copy.as_path()));
        assert!(notice.recovery_problem.is_none());
        assert!(notice.text.contains(squad_store::schema::ROLLBACK_STEPS));
    }
    room.shutdown().await.unwrap();
    let launcher = Launcher::default();
    let (room, _) = open(root.path(), &launcher, OpenMode::Interactive).await;
    assert_eq!(
        room.pending_upgrade_notice()
            .unwrap()
            .unwrap()
            .recovery_copy,
        Some(copy.clone())
    );
    std::fs::remove_file(&copy).unwrap();
    let unavailable = room.pending_upgrade_notice().unwrap().unwrap();
    assert!(
        unavailable.recovery_copy.is_none(),
        "never offer a dead recovery path"
    );
    assert!(unavailable.recovery_problem.is_some());
    assert!(unavailable.text.contains("unavailable"));
    let pending: i64 = store(&launcher)
        .call(|db| {
            Ok(
                db.query_row("SELECT count(*) FROM upgrade_notice_pending", [], |r| {
                    r.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(pending, 1, "reads and reopen never acknowledge");
    room.acknowledge_upgrade_notice().unwrap();
    room.acknowledge_upgrade_notice().unwrap();
    assert!(room.pending_upgrade_notice().unwrap().is_none());
    room.shutdown().await.unwrap();
    let (room, _) = open(root.path(), &Launcher::default(), OpenMode::Interactive).await;
    assert!(room.pending_upgrade_notice().unwrap().is_none());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn failed_room_upgrade_acknowledgment_keeps_the_durable_notice() {
    let root = tempfile::tempdir().unwrap();
    let launcher = Launcher::default();
    let (room, _) = open(root.path(), &launcher, OpenMode::Interactive).await;
    let copy = root.path().join("recovery.db");
    std::fs::write(&copy, b"fixture recovery file").unwrap();
    seed_pending(&store(&launcher), &copy);
    store(&launcher).call(|db| {
        db.execute_batch("CREATE TRIGGER refuse_notice_ack BEFORE DELETE ON upgrade_notice_pending BEGIN SELECT RAISE(ABORT,'fixture ack failure'); END;")?;
        Ok(())
    }).unwrap();
    let error = room.acknowledge_upgrade_notice().unwrap_err();
    assert_eq!(error.code, ErrorCode::INTERNAL_ERROR);
    assert!(!error.message.is_empty());
    assert!(room.pending_upgrade_notice().unwrap().is_some());
    store(&launcher)
        .call(|db| {
            db.execute_batch("DROP TRIGGER refuse_notice_ack")?;
            Ok(())
        })
        .unwrap();
    room.acknowledge_upgrade_notice().unwrap();
    assert!(room.pending_upgrade_notice().unwrap().is_none());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn closed_room_cannot_read_or_acknowledge_cached_upgrade_facts() {
    let root = tempfile::tempdir().unwrap();
    let (room, _) = open(root.path(), &Launcher::default(), OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    assert_eq!(
        room.pending_upgrade_notice().unwrap_err().code,
        ErrorCode::NOT_READY
    );
    assert_eq!(
        room.acknowledge_upgrade_notice().unwrap_err().code,
        ErrorCode::NOT_READY
    );
}

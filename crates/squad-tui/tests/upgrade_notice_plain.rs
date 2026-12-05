//! Store-independent delivery/ack contract; no clipboard or model work.
use squad_tui::upgrade_notice::plain::{Entry, ExplicitAction, NoticeSource, Pending, Recovery};
use std::{
    cell::{Cell, RefCell},
    io::{self, Write},
};
struct Source {
    value: RefCell<Option<Pending<u64>>>,
    fail_read: Cell<bool>,
    fail_ack: Cell<bool>,
    ack_calls: Cell<usize>,
    clears: Cell<usize>,
}
impl Source {
    fn new(value: Pending<u64>) -> Self {
        Self {
            value: RefCell::new(Some(value)),
            fail_read: false.into(),
            fail_ack: false.into(),
            ack_calls: 0.into(),
            clears: 0.into(),
        }
    }
}
impl NoticeSource for Source {
    type Id = u64;
    fn pending(&self) -> io::Result<Option<Pending<u64>>> {
        if self.fail_read.get() {
            return Err(io::Error::other("read failed"));
        }
        Ok(self.value.borrow().clone())
    }
    fn acknowledge(&self, id: &u64) -> io::Result<()> {
        self.ack_calls.set(self.ack_calls.get() + 1);
        if self.fail_ack.get() {
            return Err(io::Error::other("ack failed"));
        }
        if let Some(p) = self.value.borrow().as_ref()
            && p.id != *id
        {
            return Err(io::Error::other("stale id"));
        }
        if self.value.borrow_mut().take().is_some() {
            self.clears.set(self.clears.get() + 1);
        }
        Ok(())
    }
}
fn pending(path: std::path::PathBuf) -> Pending<u64> {
    Pending {
        id: 7,
        from_version: 26,
        to_version: 28,
        recovery: Recovery::Created(path),
        rollback_steps_at: "docs/data-compatibility.md".into(),
    }
}
fn fixture() -> (tempfile::TempDir, Source) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir
        .path()
        .join("a directory with spaces/復旧")
        .join("long-component/".repeat(12));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("image.db");
    std::fs::write(&path, b"fixture").unwrap();
    let source = Source::new(pending(path));
    (dir, source)
}
fn output(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}
#[test]
fn full_path_versions_and_rollback_pointer_are_one_plain_line() {
    let (_dir, source) = fixture();
    let mut entry = Entry::default();
    let mut bytes = Vec::new();
    let receipt = entry.emit(&source, &mut bytes).unwrap().unwrap();
    let line = output(&bytes);
    assert_eq!(line.lines().count(), 1);
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert!(line.contains("version 26 to 28"));
    let record = source.value.borrow();
    let Recovery::Created(path) = &record.as_ref().unwrap().recovery else {
        panic!()
    };
    assert!(line.contains(&format!("{:?}", path.as_os_str())));
    assert!(line.contains("Rollback steps: docs/data-compatibility.md"));
    assert_eq!(*receipt.id(), 7);
    assert_eq!(source.ack_calls.get(), 0);
}
#[test]
fn print_once_per_entry_but_replay_unacted_notice_on_a_later_entry() {
    let (_dir, source) = fixture();
    let mut entry = Entry::default();
    let mut bytes = Vec::new();
    {
        let _unacted_receipt = entry.emit(&source, &mut bytes).unwrap().unwrap();
    }
    assert!(entry.emit(&source, &mut bytes).unwrap().is_none());
    assert_eq!(output(&bytes).lines().count(), 1);
    let mut next = Vec::new();
    assert!(Entry::default().emit(&source, &mut next).unwrap().is_some());
    assert_eq!(source.ack_calls.get(), 0);
    assert_eq!(next, bytes);
}
#[test]
fn continue_and_copy_use_the_same_idempotent_ack_and_stop_later_output() {
    for action in [ExplicitAction::Continue, ExplicitAction::Copy] {
        let (_dir, source) = fixture();
        let mut bytes = Vec::new();
        let receipt = Entry::default().emit(&source, &mut bytes).unwrap().unwrap();
        receipt.acknowledge(&source, action).unwrap();
        receipt.acknowledge(&source, action).unwrap();
        assert_eq!(source.clears.get(), 1);
        let mut next = Vec::new();
        assert!(Entry::default().emit(&source, &mut next).unwrap().is_none());
        assert!(next.is_empty());
    }
}
struct Broken {
    flush: bool,
    bytes: Vec<u8>,
}
impl Write for Broken {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.flush {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "write failed"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush failed"))
    }
}
#[test]
fn write_or_flush_failure_cannot_acknowledge_or_suppress_retry() {
    for flush in [false, true] {
        let (_dir, source) = fixture();
        let mut entry = Entry::default();
        let mut broken = Broken {
            flush,
            bytes: Vec::new(),
        };
        assert!(entry.emit(&source, &mut broken).is_err());
        assert_eq!(source.ack_calls.get(), 0);
        assert!(source.pending().unwrap().is_some());
        let mut good = Vec::new();
        assert!(entry.emit(&source, &mut good).unwrap().is_some());
    }
}
#[test]
fn ack_failure_remains_pending_and_the_receipt_can_retry() {
    let (_dir, source) = fixture();
    let mut bytes = Vec::new();
    let receipt = Entry::default().emit(&source, &mut bytes).unwrap().unwrap();
    source.fail_ack.set(true);
    assert!(
        receipt
            .acknowledge(&source, ExplicitAction::Continue)
            .is_err()
    );
    assert!(source.pending().unwrap().is_some());
    source.fail_ack.set(false);
    receipt
        .acknowledge(&source, ExplicitAction::Continue)
        .unwrap();
    assert!(source.pending().unwrap().is_none());
}
#[test]
fn a_stale_receipt_cannot_clear_a_newer_upgrade() {
    let (_dir, source) = fixture();
    let receipt = Entry::default()
        .emit(&source, &mut Vec::new())
        .unwrap()
        .unwrap();
    source.value.borrow_mut().as_mut().unwrap().id = 8;
    assert!(
        receipt
            .acknowledge(&source, ExplicitAction::Continue)
            .is_err()
    );
    assert_eq!(source.ack_calls.get(), 0);
    assert_eq!(source.pending().unwrap().unwrap().id, 8);
}
#[test]
fn missing_or_nonfile_copy_never_prints_a_dead_path() {
    for directory in [false, true] {
        let (dir, source) = fixture();
        let path = dir.path().join("unavailable-image.db");
        if directory {
            std::fs::create_dir(&path).unwrap();
        }
        source.value.borrow_mut().as_mut().unwrap().recovery = Recovery::Created(path.clone());
        let mut bytes = Vec::new();
        Entry::default().emit(&source, &mut bytes).unwrap();
        let line = output(&bytes);
        assert!(line.contains("version 26 to 28"));
        assert!(!line.contains(path.to_str().unwrap()));
        assert!(line.contains(if directory {
            "not a regular file"
        } else {
            "no longer exists"
        }));
        assert_eq!(source.ack_calls.get(), 0);
    }
}
#[test]
fn recovery_failure_is_explicit_without_inventing_upgrade_outcome() {
    let (_dir, source) = fixture();
    source.value.borrow_mut().as_mut().unwrap().recovery =
        Recovery::Failed("permission denied\nretry later\u{1b}[31m".into());
    let mut bytes = Vec::new();
    Entry::default().emit(&source, &mut bytes).unwrap();
    let line = output(&bytes);
    assert!(line.contains("version 26 to 28"));
    assert!(!line.contains("was not completed"));
    assert!(line.contains("Recovery copy failed: permission denied"));
    assert!(!line.contains("Session upgraded"));
    assert_eq!(line.lines().count(), 1);
    assert!(!bytes.contains(&27));
    assert_eq!(source.ack_calls.get(), 0);
}
#[test]
fn no_upgrade_or_read_error_has_no_output_or_ack() {
    let (_dir, source) = fixture();
    source.value.borrow_mut().take();
    let mut bytes = Vec::new();
    assert!(
        Entry::default()
            .emit(&source, &mut bytes)
            .unwrap()
            .is_none()
    );
    assert!(bytes.is_empty());
    source.fail_read.set(true);
    assert!(Entry::default().emit(&source, &mut bytes).is_err());
    assert!(bytes.is_empty());
    assert_eq!(source.ack_calls.get(), 0);
}
#[test]
fn missing_facts_fail_before_output_and_remain_pending() {
    for invalid in ["versions", "steps"] {
        let (_dir, source) = fixture();
        {
            let mut p = source.value.borrow_mut();
            let p = p.as_mut().unwrap();
            if invalid == "versions" {
                p.to_version = p.from_version;
            } else {
                p.rollback_steps_at.clear();
            }
        }
        let mut bytes = Vec::new();
        assert!(Entry::default().emit(&source, &mut bytes).is_err());
        assert!(bytes.is_empty());
        assert_eq!(source.ack_calls.get(), 0);
    }
}
#[test]
fn control_bytes_in_paths_and_pointer_cannot_create_extra_lines_or_terminal_commands() {
    let (dir, source) = fixture();
    let path = dir.path().join("image\nsecond-line.db");
    std::fs::write(&path, b"image").unwrap();
    {
        let mut p = source.value.borrow_mut();
        let p = p.as_mut().unwrap();
        p.recovery = Recovery::Created(path);
        p.rollback_steps_at = "docs/steps\nnext\u{1b}[31m".into();
    }
    let mut bytes = Vec::new();
    Entry::default().emit(&source, &mut bytes).unwrap();
    assert_eq!(output(&bytes).lines().count(), 1);
    assert!(!bytes.contains(&27));
}

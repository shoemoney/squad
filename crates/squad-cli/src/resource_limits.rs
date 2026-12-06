//! Diagnose small inherited descriptor budgets before allocating a room.
// A room member can have concurrent streams, generation lookups, store/WAL
// handles, terminal readers and reactors. Leave headroom for reconnect overlap
// and local tools; this is a conservative recommendation, not a hard minimum.
// A 12-member room needs 1024.
#[cfg(unix)]
const BASE: u64 = 256;
#[cfg(unix)]
const PER_MEMBER: u64 = 64;

/// Warn when the shell's open-file limit is too small for a room of `members`.
pub fn warn_if_low(members: usize) {
    #[cfg(unix)]
    if let Some(limit) = rustix::process::getrlimit(rustix::process::Resource::Nofile).current
        && let Some(message) = warning(limit, members)
    {
        eprintln!("{message}");
    }
    #[cfg(not(unix))]
    let _ = members;
}

#[cfg(unix)]
fn recommended(members: usize) -> u64 {
    BASE + PER_MEMBER * u64::try_from(members.max(1)).unwrap_or(u64::MAX / PER_MEMBER - BASE)
}

#[cfg(unix)]
fn warning(limit: u64, members: usize) -> Option<String> {
    let needed = recommended(members);
    (limit < needed).then(|| format!(
        "Warning: this shell allows only {limit} open files. A {members}-member room may run out during simultaneous replies.\n  > Recommended: quit with Ctrl+C, run `ulimit -n {needed}`, then start Squad again.\n    Or use fewer members; Ctrl+C exits."
    ))
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn small_limits_explain_the_fix_and_room_risk() {
        let message = super::warning(256, 12).unwrap();
        assert!(message.contains("256 open files"));
        assert!(message.contains("12-member"));
        assert!(message.contains("ulimit -n 1024"));
        assert!(super::warning(1024, 12).is_none());
        assert!(super::warning(65536, 12).is_none());
    }

    #[test]
    fn the_warning_names_the_real_member_count_and_skips_a_sufficient_limit() {
        let message = super::warning(256, 5).unwrap();
        assert!(message.contains("A 5-member room"), "{message}");
        assert!(!message.contains("12-member"), "{message}");
        assert!(message.contains("ulimit -n 576"), "{message}");
        assert!(super::warning(576, 5).is_none());
        assert!(super::warning(384, 2).is_none());
    }
}

//! Diagnose small inherited descriptor budgets before allocating a room.
// A 12-member room can have concurrent streams, generation lookups, store/WAL
// handles, terminal readers and reactors. Leave headroom for reconnect overlap
// and local tools; this is a conservative recommendation, not a hard minimum.
#[cfg(unix)]
const RECOMMENDED: u64 = 1024;

pub fn warn_if_low() {
    #[cfg(unix)]
    if let Some(limit) = rustix::process::getrlimit(rustix::process::Resource::Nofile).current
        && let Some(message) = warning(limit)
    {
        eprintln!("{message}");
    }
}

#[cfg(unix)]
fn warning(limit: u64) -> Option<String> {
    (limit < RECOMMENDED).then(|| format!(
        "Warning: this shell allows only {limit} open files. A 12-member room may run out during simultaneous replies.\n  > Recommended: quit with Ctrl+C, run `ulimit -n {RECOMMENDED}`, then start Squad again.\n    Or use fewer members; Ctrl+C exits."
    ))
}

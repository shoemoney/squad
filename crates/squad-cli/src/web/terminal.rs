//! Enter in the terminal that runs `squad -w` asks for a new sign-in link.

/// Call `enter` each time Enter is pressed. False, and nothing is watched, unless stdin is a
/// terminal: a service, a pipe or /dev/null must never produce links. `watching` hears when the
/// watch starts and when it ends for good (Ctrl+D, or the terminal is gone).
#[cfg(unix)]
pub(super) fn on_enter(
    enter: impl Fn() + Send + 'static,
    watching: impl Fn(bool) + Send + 'static,
) -> bool {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() {
        return false;
    }
    watching(true);
    // A plain thread: it never holds up Ctrl+C or the shutdown.
    std::thread::spawn(move || {
        watch(&enter);
        watching(false);
    });
    true
}

#[cfg(not(unix))]
pub(super) fn on_enter(_: impl Fn() + Send + 'static, _: impl Fn(bool) + Send + 'static) -> bool {
    false
}

#[cfg(unix)]
fn watch(enter: &dyn Fn()) {
    use nix::sys::signal::{SigSet, Signal};
    use rustix::{
        event::{PollFd, PollFlags, Timespec, poll},
        io::Errno,
    };
    // Reading the terminal from the background (`squad -w &`, or Ctrl+Z then `bg`) raises SIGTTIN,
    // which would stop the whole server. With it blocked on this thread the read fails with EIO
    // instead, however late the move to the background happens.
    let mut ttin = SigSet::empty();
    ttin.add(Signal::SIGTTIN);
    if ttin.thread_block().is_err() {
        return;
    }
    let stdin = std::io::stdin();
    let tick = Timespec {
        tv_sec: 0,
        tv_nsec: 500_000_000,
    };
    loop {
        let mut ready = [PollFd::new(&stdin, PollFlags::IN)];
        match poll(&mut ready, Some(&tick)) {
            Ok(0) | Err(Errno::INTR) => continue,
            Ok(_) => {}
            Err(_) => return,
        }
        // Hung up or no longer a usable descriptor: nothing more will come.
        let gone = PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL;
        if ready[0].revents().intersects(gone) {
            return;
        }
        let mut typed = [0u8; 256];
        match rustix::io::read(&stdin, &mut typed) {
            // The terminal is gone, or Ctrl+D: stop for good rather than spin.
            Ok(0) => return,
            Ok(n) if typed[..n].contains(&b'\n') => enter(),
            Ok(_) | Err(Errno::INTR | Errno::AGAIN) => {}
            // In the background: wait to be brought forward again.
            Err(Errno::IO) => std::thread::sleep(std::time::Duration::from_millis(500)),
            Err(_) => return,
        }
    }
}

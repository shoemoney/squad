//! Enter in the terminal that runs `squad -w` asks for a new sign-in link.

/// Call `enter` each time Enter is pressed. False, and nothing is watched, unless stdin is a
/// terminal: a service, a pipe or /dev/null must never produce links.
#[cfg(unix)]
pub(super) fn on_enter(enter: impl Fn() + Send + 'static) -> bool {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() {
        return false;
    }
    // A plain thread: it never holds up Ctrl+C or the shutdown.
    std::thread::spawn(move || watch(&enter));
    true
}

#[cfg(not(unix))]
pub(super) fn on_enter(_: impl Fn() + Send + 'static) -> bool {
    false
}

#[cfg(unix)]
fn watch(enter: &dyn Fn()) {
    use rustix::{
        event::{PollFd, PollFlags, Timespec, poll},
        io::Errno,
        process::getpgrp,
        termios::tcgetpgrp,
    };
    let stdin = std::io::stdin();
    let tick = Timespec {
        tv_sec: 0,
        tv_nsec: 500_000_000,
    };
    loop {
        // Reading the terminal from the background (`squad -w &`) would stop the whole server.
        if tcgetpgrp(&stdin).is_ok_and(|group| group != getpgrp()) {
            std::thread::sleep(std::time::Duration::from_millis(500));
            continue;
        }
        match poll(&mut [PollFd::new(&stdin, PollFlags::IN)], Some(&tick)) {
            Ok(0) | Err(Errno::INTR) => continue,
            Ok(_) => {}
            Err(_) => return,
        }
        let mut typed = [0u8; 256];
        match rustix::io::read(&stdin, &mut typed) {
            // The terminal is gone, or Ctrl+D: stop for good rather than spin.
            Ok(0) => return,
            Ok(n) if typed[..n].contains(&b'\n') => enter(),
            Ok(_) | Err(Errno::INTR | Errno::AGAIN) => {}
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod index_wait_tests {
    use super::*;
    use std::{cell::{Cell, RefCell}, time::Duration};

    #[test]
    fn live_index_owner_reports_wait_and_stops_at_total_budget() {
        let clock = Cell::new(Duration::ZERO);
        let messages = RefCell::new(Vec::new());
        let tries = Cell::new(0);
        let error = wait_for_index(
            || { tries.set(tries.get()+1); Err::<(), _>(std::io::Error::from(std::io::ErrorKind::WouldBlock)) },
            || clock.get(),
            || clock.set(clock.get()+Duration::from_secs(1)),
            |message| messages.borrow_mut().push(message.to_owned()),
        ).unwrap_err();
        assert_eq!(clock.get(), INDEX_WAIT_LIMIT);
        assert_eq!(messages.borrow().len(), 1);
        let notice = &messages.borrow()[0];
        assert!(notice.contains("session index"));
        assert!(notice.contains("Ctrl+C"));
        assert!(notice.contains("30 seconds"));
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        for label in ["Retry:", "Inspect:", "Cancel:"] { assert!(error.to_string().contains(label), "{error}"); }
        assert!(tries.get() > 1);
    }

    #[test]
    fn queued_index_owner_can_release_after_the_former_five_second_cutoff() {
        let clock = Cell::new(Duration::ZERO);
        let notices = Cell::new(0);
        let result = wait_for_index(
            || if clock.get() >= Duration::from_secs(6) { Ok(17) } else { Err(std::io::Error::from(std::io::ErrorKind::WouldBlock)) },
            || clock.get(),
            || clock.set(clock.get()+Duration::from_secs(1)),
            |_| notices.set(notices.get()+1),
        ).unwrap();
        assert_eq!(result,17);
        assert_eq!(clock.get(),Duration::from_secs(6));
        assert_eq!(notices.get(),1);
    }

    #[test]
    fn immediate_index_acquisition_and_permanent_error_do_not_wait_or_report() {
        assert_eq!(wait_for_index(|| Ok::<_,std::io::Error>(19), || Duration::ZERO, || panic!("no wait"), |_| panic!("no notice")).unwrap(),19);
        let error = wait_for_index(|| Err::<(),_>(std::io::Error::from(std::io::ErrorKind::PermissionDenied)), || Duration::ZERO, || panic!("no wait"), |_| panic!("no notice")).unwrap_err();
        assert_eq!(error.kind(),std::io::ErrorKind::PermissionDenied);
    }
}

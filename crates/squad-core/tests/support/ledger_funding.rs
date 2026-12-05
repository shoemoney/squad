//! Reservation cash lives in one durable source at a time.
pub const LIVE_HOLDS: &str = "SELECT amount_micros, 'reservation' state FROM reservations
    UNION ALL
    SELECT amount_micros, state FROM admission_starts
    WHERE state IN ('prepared','sending','unknown')
    UNION ALL
    SELECT held_micros, 'prepaid-job' FROM admission_jobs WHERE held_micros>0";

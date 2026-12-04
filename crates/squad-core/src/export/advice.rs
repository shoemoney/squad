//! Additive qualifications; these do not validate or rewrite authored advice.
pub const GRILL_SUMMARY: &str =
    "Untested model procedure; safety and backup/restore are not verified.";
pub const GRILL: &str = "Untested model procedure. Model questioning does not establish that commands are safe or that backup/restore works. Inspect paths and permissions and test on disposable data before use. Retention counts, availability, integrity and transfer success are proposed, not measured; checksums alone do not establish authenticity.";

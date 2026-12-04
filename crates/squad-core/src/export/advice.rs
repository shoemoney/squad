//! Additive qualifications; these do not validate or rewrite authored advice.
pub const GRILL_SUMMARY: &str =
    "Untested model procedure; safety and backup/restore are not verified.";
pub const GRILL: &str = "Untested model procedure. Model questioning does not establish that commands are safe or that backup/restore works. Inspect paths and permissions and test on disposable data before use. Retention counts, availability, integrity and transfer success are proposed, not measured; checksums alone do not establish authenticity.";

pub const DEBUG_SUMMARY: &str = "Model procedure; not run or safety-verified by Squad.";
pub const DEBUG: &str = "This procedure and its safety classification come from a model and have not been run or independently checked by Squad. Check the procedure against the original limits before running it.";

pub const SURVEY: &str =
    "Model interpretation; verify attribution against recorded ballots, not the narrative alone.";

pub const NEGOTIATE_SUMMARY: &str = "Compliance with your limits is unverified.";
pub const NEGOTIATE: &str = "Compliance with your limits is unverified. Our-side limits may have been inferred by a model; the compliance judgment has not been checked. Confirm BATNAs, concessions and every offer against your original limits before use.";

pub const CROSSCHECK_SUMMARY: &str = "Model-inferred coverage; no verified guarantee.";
pub const CROSSCHECK: &str = "Model-inferred coverage; no verified guarantee. Coverage judgments and location or deployment inferences come from models. Backup durability and recovery have not been tested. Check the source plan and cited passages beside the report before relying on its conclusions.";

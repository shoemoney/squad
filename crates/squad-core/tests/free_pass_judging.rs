use squad_core::{orchestrator::tournament::redact, router::tournament_jury::redact_author};

// Frozen identity maps from older runs can already contain version fragments.
// Protect both the judge and peer-voting boundaries without changing those maps.
#[test]
fn tournament_blinding_preserves_substantive_numbers_in_old_identity_maps() {
    let tokens = [
        "openai/gpt-5",
        "openai",
        "gpt",
        "5",
        "3",
        "2",
        "0",
        "3.11",
        "ultra",
    ]
    .map(str::to_owned);
    let entry = "Use Python 3.11, SQL id=3, and >2 characters.\n\
                 2. Day 3: allow 5 hours; start at 0.\n\
                 I am ULTRA, using openai/gpt-5.";
    let expected = "Use Python 3.11, SQL id=3, and >2 characters.\n\
                    2. Day 3: allow 5 hours; start at 0.\n\
                    I am [redacted], using [redacted].";
    assert_eq!(redact(entry, &tokens), expected);
    assert_eq!(
        redact_author(entry, &"ultra".parse().unwrap(), &tokens),
        expected
    );
}

#[test]
fn tournament_blinding_still_hides_named_model_versions_and_unicode_identities() {
    let tokens = ["provider/model-3.5", "MÖDEL", "3", "5"].map(str::to_owned);
    assert_eq!(
        redact(
            "Mödel uses provider/model-3.5 for 3 days and 5 tests.",
            &tokens
        ),
        "[redacted] uses [redacted] for 3 days and 5 tests."
    );
}

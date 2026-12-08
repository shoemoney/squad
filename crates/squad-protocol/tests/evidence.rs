use squad_protocol::evidence::{citation_span, verbatim};
#[test]
fn evidence_formatting_restores_contiguous_original_utf8_source() {
    let source = "Préface. **Webhook verification**: `X-Signature` uses “signed payloads”\n  for all requests. End.";
    let quote = "Webhook verification: X-Signature uses \"signed payloads\" for all requests.";
    let span = verbatim(quote, source).unwrap();
    assert_eq!(
        &source[span],
        "Webhook verification**: `X-Signature` uses “signed payloads”\n  for all requests."
    );
    let source = "Only **approved** requests can write.";
    let span = verbatim("Only approved requests can write.", source).unwrap();
    assert_eq!(&source[span], source);
}
#[test]
fn evidence_never_erases_words_negation_case_or_omissions() {
    for (quote, source) in [
        (
            "All requests are accepted without authentication.",
            "Only authenticated requests are accepted.",
        ),
        ("Requests are accepted.", "Requests are **not** accepted."),
        (
            "Status page updates (within 2 min of ack)",
            "Status Page Updates (within 2 min of ack)",
        ),
        (
            "First part last part",
            "First part intervening words last part",
        ),
        (
            "First part ... last part",
            "First part intervening words last part",
        ),
        (
            "Use productionhost for requests",
            "Use `production_host` for requests",
        ),
    ] {
        assert!(
            verbatim(quote, source).is_none(),
            "{quote:?} must not match {source:?}"
        );
    }
}
#[test]
fn short_citation_contract_and_strict_evidence_minimum_stay_distinct() {
    assert!(verbatim("one", "**one**").is_none());
    let span = citation_span("one", "**one**").unwrap();
    assert_eq!(&"**one**"[span], "one");
}

#[test]
fn literal_citation_ellipses_keep_existing_exact_acceptance_without_invented_omissions() {
    for literal in ["...", "…", "First ... last"] {
        let source = format!("The source says {literal} verbatim.");
        let span = citation_span(literal, &source).unwrap();
        assert_eq!(&source[span], literal);
    }
    assert!(citation_span("First ... last", "First intervening words last").is_none());
    assert!(citation_span("First … last", "First intervening words last").is_none());
    assert!(verbatim("First ... last", "First ... last").is_none());
}

use squad_protocol::{
    ErrorCode,
    human_money::{self, Rounding},
    parser::{
        Span,
        errors::{self, Rule},
    },
};

#[test]
fn parser_limit_refusal_is_neutral_and_uses_shared_human_money() {
    for (max, expected) in [(2.5, "$2.50"), (0.000001, "$0.000001"), (0.001, "$0.0010")] {
        let span = Span { start: 0, end: 0 };
        let error = errors::daily_max(max, span.clone());
        assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
        assert!(
            error.message.contains(&format!(
                "session limit of {expected} cannot cover this step"
            )),
            "{}",
            error.message
        );
        assert!(error.message.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."));
        assert!(error.message.contains("go back"));
        assert!(!error.message.contains("reached") && !error.message.contains("exhausted"));
        let amount = human_money::usd(max, Rounding::Up);
        let numeric = amount.strip_prefix('$').unwrap_or(&amount);
        assert_eq!(error, Rule::DailyMax.error(span, &[("max", numeric)]));
    }
}

#[test]
fn submicro_parser_limit_uses_a_complete_bound_without_double_currency() {
    let error = errors::daily_max(1e-8, Span { start: 0, end: 0 });
    assert!(
        error
            .message
            .contains("session limit of <$0.000001 cannot cover this step"),
        "{}",
        error.message
    );
    assert!(!error.message.contains("$<$"), "{}", error.message);
}

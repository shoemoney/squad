use squad_protocol::human_money::{
    self,
    Rounding::{Down, Nearest, Up},
};
#[test]
fn equal_reservation_and_remaining_stay_equal_when_affordable() {
    assert_eq!(
        human_money::compare_micros((4999, Up), (4999, Down)),
        ["$0.004999", "$0.004999"]
    );
    assert_eq!(
        human_money::compare_usd((0.004999, Up), (0.004999, Down)),
        ["$0.004999", "$0.004999"]
    );
}
#[test]
fn budget_components_add_up_without_changing_ledger() {
    let parts = [(14999, Nearest), (14999, Up), (2, Down)];
    assert_eq!(
        human_money::sum_micros(&parts, (30000, Up)),
        (
            vec!["$0.014999".into(), "$0.014999".into(), "$0.000002".into()],
            "$0.03".into()
        )
    );
    assert_eq!(parts, [(14999, Nearest), (14999, Up), (2, Down)]);
}
#[test]
fn five_stage_bounds_add_up_to_the_full_path_bound() {
    assert_eq!(
        human_money::sum_micros(&[(10001, Up); 5], (50005, Up)),
        (vec!["$0.010001".into(); 5], "$0.050005".into())
    );
    assert_eq!(
        human_money::sum_usd(&[(0.010001, Up); 5], (0.050005, Up)),
        (vec!["$0.010001".into(); 5], "$0.050005".into())
    );
}
#[test]
fn ordinary_prices_keep_the_canonical_display_when_context_is_consistent() {
    assert_eq!(
        human_money::compare_micros((1250000, Up), (2000000, Down)),
        ["$1.25", "$2.00"]
    );
    assert_eq!(
        human_money::sum_micros(&[(100000, Nearest), (200000, Up)], (300000, Up)),
        (vec!["$0.10".into(), "$0.20".into()], "$0.30".into())
    );
    assert_eq!(
        human_money::compare_usd((1.25, Up), (2., Down)),
        ["$1.25", "$2.00"]
    );
}
#[test]
fn signed_money_preserves_order_and_sum_at_contextual_precision() {
    assert_eq!(
        human_money::compare_micros((-4999, Up), (-4999, Down)),
        ["$-0.004999", "$-0.004999"]
    );
    assert_eq!(
        human_money::sum_micros(&[(-14999, Nearest), (14999, Up)], (0, Nearest)),
        (vec!["$-0.015".into(), "$0.015".into()], "$0.00".into())
    );
}
#[test]
fn distinct_amounts_do_not_look_equal_after_rounding() {
    assert_eq!(
        human_money::compare_micros((10001, Up), (10002, Down)),
        ["$0.010001", "$0.010002"]
    );
}

#[test]
fn stage_sum_and_affordability_share_one_precision() {
    use squad_protocol::human_money::{
        Rounding::{Down, Up},
        sum_compare_usd,
    };
    // Sum alone becomes consistent at three decimals, but equal available funds
    // require six. Refining only the total would break the displayed sum again.
    assert_eq!(
        sum_compare_usd(
            &[(0.005, Up), (0.009999, Up)],
            (0.014999, Up),
            (0.014999, Down)
        ),
        (
            vec!["$0.0050".into(), "$0.009999".into()],
            "$0.014999".into(),
            "$0.014999".into()
        )
    );
}
#[test]
fn consistent_stage_sum_and_funds_keep_ordinary_prices() {
    use squad_protocol::human_money::{
        Rounding::{Down, Up},
        sum_compare_usd,
    };
    assert_eq!(
        sum_compare_usd(&[(0.10, Up), (0.20, Up)], (0.30, Up), (1., Down)),
        (
            vec!["$0.10".into(), "$0.20".into()],
            "$0.30".into(),
            "$1.00".into()
        )
    );
}

#[test]
fn likely_reservation_and_available_funds_share_precision() {
    use squad_protocol::human_money::quote_usd;
    assert_eq!(
        quote_usd(0.004999, 0.004999, 0.004999),
        ["$0.004999", "$0.004999", "$0.004999"]
    );
}
#[test]
fn ordinary_likely_reservation_and_available_prices_are_unchanged() {
    use squad_protocol::human_money::quote_usd;
    assert_eq!(quote_usd(0.34, 1.25, 18.84), ["$0.34", "$1.25", "$18.84"]);
}
#[test]
fn distinct_likely_and_reservation_do_not_look_equal() {
    use squad_protocol::human_money::quote_usd;
    assert_eq!(
        quote_usd(0.010001, 0.01, 1.0),
        ["$0.010001", "$0.01", "$1.00"]
    );
}
#[test]
fn signed_quote_orderings_are_preserved_without_changing_policy() {
    use squad_protocol::human_money::quote_usd;
    assert_eq!(
        quote_usd(-0.004999, -0.004999, -0.004999),
        ["$-0.004999", "$-0.004999", "$-0.004999"]
    );
}

#[test]
fn fractional_micro_estimate_does_not_disable_affordability_display() {
    assert_eq!(
        human_money::quote_usd(0.003412345, 0.004999, 0.004999),
        ["$0.0034", "$0.004999", "$0.004999"]
    );
}
#[test]
fn every_public_money_helper_caps_decimal_places() {
    for zero in [0.0, -0.0] {
        for role in [Nearest, Up, Down] {
            assert_eq!(human_money::usd(zero, role), "$0.00");
        }
    }
    for value in [
        f64::from_bits(1),
        1e-100,
        0.00000001,
        0.00000104,
        0.00000199,
        -1e-100,
    ] {
        for role in [Nearest, Up, Down] {
            let values = vec![
                human_money::usd(value, role),
                human_money::compare_usd((value, role), (1., Down))[0].clone(),
                human_money::sum_usd(&[(value, role)], (value, Up)).0[0].clone(),
                human_money::sum_compare_usd(&[(value, role)], (value, Up), (1., Down)).0[0]
                    .clone(),
                human_money::quote_usd(value, 0.000001, 1.)[0].clone(),
            ];
            for shown in values {
                let decimals = shown.split_once('.').map_or(0, |(_, part)| {
                    part.chars().take_while(char::is_ascii_digit).count()
                });
                assert!(decimals <= 6, "{value} {role:?}: {shown}");
                assert!(
                    !shown.contains("$0.00")
                        || shown.contains("$0.000001")
                        || shown.contains("$0.000002"),
                    "nonzero amount lost: {shown}"
                );
            }
        }
    }
}

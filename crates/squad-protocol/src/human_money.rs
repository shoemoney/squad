//! Shared human currency display. Numeric wire values and ledgers stay unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    Nearest,
    Up,
    Down,
}
fn rounded_units(value: i128, quantum: i128, rounding: Rounding) -> i128 {
    let sign = value.signum();
    let value = value.unsigned_abs();
    let quantum = quantum as u128;
    let rounding = if sign < 0 {
        match rounding {
            Rounding::Up => Rounding::Down,
            Rounding::Down => Rounding::Up,
            Rounding::Nearest => Rounding::Nearest,
        }
    } else {
        rounding
    };
    let rounded = match rounding {
        Rounding::Up => value.div_ceil(quantum),
        Rounding::Down => value / quantum,
        Rounding::Nearest => (value + quantum / 2) / quantum,
    };
    // For large inputs the cent quantum keeps the rounded unit count in i128.
    (rounded as i128) * sign
}
/// Format exact ledger microdollars, applying direction only to display.
pub fn micros(value: impl Into<i128>, rounding: Rounding) -> String {
    let value = value.into();
    let absolute = value.unsigned_abs();
    let precision = if absolute == 0 || absolute >= 10_000 {
        2
    } else {
        // Keep two significant digits below a cent, bounded by the exact
        // microdollar precision (one microdollar is $0.000001).
        let digits = absolute.to_string().len();
        6 - digits.saturating_sub(2)
    };
    let quantum = 10_i128.pow(6 - precision as u32);
    let units = rounded_units(value, quantum, rounding);
    if precision > 2 {
        let rounded = units * quantum;
        if rounded.abs() >= 10_000 || rounded.abs().to_string().len() > absolute.to_string().len() {
            return micros(rounded, rounding);
        }
    }
    let sign = if units < 0 { "-" } else { "" };
    let scale = 10_i128.pow(precision as u32);
    format!(
        "${sign}{}.{:0precision$}",
        units.abs() / scale,
        units.abs() % scale
    )
}
/// Format a quote or reported amount without changing its numeric authority.
pub fn usd(value: f64, rounding: Rounding) -> String {
    if !value.is_finite() {
        return "unavailable".into();
    }
    if value == 0. {
        return micros(0, rounding);
    }
    // A sub-micro amount cannot be written exactly within the six-place UI
    // limit. Show its strict bound instead of inventing zero or extra room.
    if value.abs() < 0.000001 {
        return if value.is_sign_negative() {
            ">$-0.000001"
        } else {
            "<$0.000001"
        }
        .into();
    }
    // Every finite f64 at this magnitude is already an integral dollar value.
    // Preserve that exact integer instead of abbreviating its decimal digits.
    if value.abs() >= (1_u64 << 52) as f64 {
        return format!("${value:.2}");
    }
    // Round the shortest decimal representation, rather than multiplying a
    // binary float by a decimal scale. Exact tiny thresholds must not gain an
    // extra significant digit from floating-point multiplication or division.
    let scientific = format!("{:e}", value.abs());
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return "unavailable".into();
    };
    let Ok(exponent) = exponent.parse::<i32>() else {
        return "unavailable".into();
    };
    let mut precision = if exponent >= -2 {
        2
    } else {
        ((1 - exponent) as usize).min(6)
    };
    let Ok(keep) = usize::try_from(exponent + 1 + precision as i32) else {
        return "unavailable".into();
    };
    let mut digits = mantissa.replace('.', "").into_bytes();
    let negative = value.is_sign_negative();
    let magnitude_rounding = match (negative, rounding) {
        (true, Rounding::Up) => Rounding::Down,
        (true, Rounding::Down) => Rounding::Up,
        (_, rounding) => rounding,
    };
    let increment = match magnitude_rounding {
        Rounding::Up => digits.iter().skip(keep).any(|digit| *digit != b'0'),
        Rounding::Down => false,
        Rounding::Nearest => digits.get(keep).is_some_and(|digit| *digit >= b'5'),
    };
    digits.truncate(keep);
    digits.resize(keep, b'0');
    if increment {
        let mut carry = true;
        for digit in digits.iter_mut().rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                carry = false;
                break;
            }
        }
        if carry {
            digits.insert(0, b'1');
        }
    }
    let mut units: String = digits.into_iter().map(char::from).collect();
    let exact_micros = if precision <= 6 {
        units
            .parse::<i128>()
            .ok()
            .and_then(|units| units.checked_mul(10_i128.pow(6 - precision as u32)))
    } else {
        let drop = precision - 6;
        (units.len() > drop
            && units[units.len() - drop..]
                .bytes()
                .all(|digit| digit == b'0'))
        .then(|| units[..units.len() - drop].parse::<i128>().ok())
        .flatten()
    };
    if let Some(amount) = exact_micros {
        return micros(if negative { -amount } else { amount }, rounding);
    }
    // A carry below microdollar precision can leave a third significant zero.
    while precision > 2 && units.len() > 2 && units.ends_with('0') {
        units.pop();
        precision -= 1;
    }
    let sign = if negative { "-" } else { "" };
    if units.len() > precision {
        let split = units.len() - precision;
        format!("${sign}{}.{}", &units[..split], &units[split..])
    } else {
        format!("${sign}0.{}{units}", "0".repeat(precision - units.len()))
    }
}

/// Format related ledger amounts without reversing or hiding their raw ordering.
/// Ordinary role rounding is retained when truthful; linked values gain only
/// the extra decimal places needed, up to exact six-place microdollars.
pub fn compare_micros(left: (i128, Rounding), right: (i128, Rounding)) -> [String; 2] {
    let ordinary = [micros(left.0, left.1), micros(right.0, right.1)];
    let correct = |shown: &[String; 2]| {
        displayed_micros(&shown[0])
            .zip(displayed_micros(&shown[1]))
            .is_some_and(|(l, r)| l.cmp(&r) == left.0.cmp(&right.0))
    };
    if correct(&ordinary) {
        return ordinary;
    }
    for precision in 3..=6 {
        let shown = [
            context_micros(left, precision),
            context_micros(right, precision),
        ];
        if correct(&shown) {
            return shown;
        }
    }
    [context_micros(left, 6), context_micros(right, 6)]
}
/// Format a declared parts/total relationship. The caller supplies authoritative
/// components; this never changes ledger values or manufactures a balanced sum.
/// If the raw components do not equal the total, ordinary formatting is retained.
pub fn sum_micros(parts: &[(i128, Rounding)], total: (i128, Rounding)) -> (Vec<String>, String) {
    let ordinary = (
        parts.iter().map(|p| micros(p.0, p.1)).collect::<Vec<_>>(),
        micros(total.0, total.1),
    );
    let raw_sum = parts.iter().try_fold(0_i128, |sum, p| sum.checked_add(p.0));
    if raw_sum != Some(total.0) {
        return ordinary;
    }
    let correct = |shown: &(Vec<String>, String)| {
        let sum = shown
            .0
            .iter()
            .try_fold(0_i128, |sum, p| sum.checked_add(displayed_micros(p)?));
        sum.zip(displayed_micros(&shown.1))
            .is_some_and(|(sum, total)| sum == total)
    };
    if correct(&ordinary) {
        return ordinary;
    }
    for precision in 3..=6 {
        let shown = (
            parts
                .iter()
                .map(|p| context_micros(*p, precision))
                .collect(),
            context_micros(total, precision),
        );
        if correct(&shown) {
            return shown;
        }
    }
    (
        parts.iter().map(|p| context_micros(*p, 6)).collect(),
        context_micros(total, 6),
    )
}
fn displayed_micros(text: &str) -> Option<i128> {
    let text = text.strip_prefix('$')?;
    let (whole, fraction) = text.split_once('.')?;
    if fraction.len() > 6 {
        return None;
    }
    let negative = whole.starts_with('-');
    let whole = whole.trim_start_matches('-').parse::<i128>().ok()?;
    let fraction = fraction.parse::<i128>().ok()? * 10_i128.pow(6 - fraction.len() as u32);
    let amount = whole.checked_mul(1_000_000)?.checked_add(fraction)?;
    if negative {
        amount.checked_neg()
    } else {
        Some(amount)
    }
}
fn context_micros(amount: (i128, Rounding), precision: u32) -> String {
    let ordinary = micros(amount.0, amount.1);
    // An already exact display needs no padding: whole cents keep two places,
    // and exact tiny values keep their canonical significant digits.
    if displayed_micros(&ordinary) == Some(amount.0) {
        return ordinary;
    }
    // Never discard the canonical nonzero precision of a tiny amount.
    let existing = ordinary
        .split_once('.')
        .map_or(2, |(_, digits)| digits.len() as u32);
    let precision = precision.clamp(existing, 6);
    if precision == 6 {
        let magnitude = amount.0.unsigned_abs();
        return format!(
            "${}{}.{:06}",
            if amount.0 < 0 { "-" } else { "" },
            magnitude / 1_000_000,
            magnitude % 1_000_000
        );
    }
    let units = rounded_units(amount.0, 10_i128.pow(6 - precision), amount.1);
    let scale = 10_u128.pow(precision);
    let magnitude = units.unsigned_abs();
    format!(
        "${}{}.{:0width$}",
        if units < 0 { "-" } else { "" },
        magnitude / scale,
        magnitude % scale,
        width = precision as usize
    )
}
fn contextual_ledger(value: f64) -> Option<i128> {
    if !value.is_finite() {
        return None;
    }
    let scaled = value * 1_000_000.;
    // Quote fields carry ledger microdollars through f64. Accept only values
    // equal to integer microdollars within representation error; do not erase
    // fractional-micro prices or their existing nonzero canonical display.
    let integer = scaled.round();
    if scaled.abs() >= i64::MAX as f64
        || (value != 0. && integer == 0.)
        || (scaled - integer).abs() > 8. * f64::EPSILON * scaled.abs().max(1.)
    {
        return None;
    }
    Some(integer as i128)
}
/// Quote equivalent of compare_micros. Exact ledger-micro values can gain up to
/// six places; non-ledger or invalid inputs keep the ordinary formatter output.
pub fn compare_usd(left: (f64, Rounding), right: (f64, Rounding)) -> [String; 2] {
    let ordinary = [usd(left.0, left.1), usd(right.0, right.1)];
    let shown = ordinary[0]
        .strip_prefix('$')
        .and_then(|s| s.parse::<f64>().ok())
        .zip(
            ordinary[1]
                .strip_prefix('$')
                .and_then(|s| s.parse::<f64>().ok()),
        );
    if shown.is_some_and(|(l, r)| l.partial_cmp(&r) == left.0.partial_cmp(&right.0)) {
        return ordinary;
    }
    match (contextual_ledger(left.0), contextual_ledger(right.0)) {
        (Some(l), Some(r)) if l.cmp(&r).is_eq() == (left.0 == right.0) => {
            compare_micros((l, left.1), (r, right.1))
        }
        _ => ordinary,
    }
}
/// Quote equivalent of sum_micros, retaining raw values and declared relations.
pub fn sum_usd(parts: &[(f64, Rounding)], total: (f64, Rounding)) -> (Vec<String>, String) {
    let ordinary = (
        parts.iter().map(|p| usd(p.0, p.1)).collect::<Vec<_>>(),
        usd(total.0, total.1),
    );
    let shown_sum = ordinary
        .0
        .iter()
        .try_fold(0_i128, |sum, p| sum.checked_add(displayed_micros(p)?));
    if shown_sum
        .zip(displayed_micros(&ordinary.1))
        .is_some_and(|(s, t)| s == t)
    {
        return ordinary;
    }
    let values: Option<Vec<_>> = parts
        .iter()
        .map(|p| Some((contextual_ledger(p.0)?, p.1)))
        .collect();
    match (values, contextual_ledger(total.0)) {
        (Some(parts), Some(total_value)) => sum_micros(&parts, (total_value, total.1)),
        _ => ordinary,
    }
}
/// Format stage bounds, their declared total and available funds together.
/// One shared refinement (at most six decimals) preserves both the displayed
/// sum and the total/funds relation. Raw authority remains unchanged.
pub fn sum_compare_usd(
    parts: &[(f64, Rounding)],
    total: (f64, Rounding),
    remaining: (f64, Rounding),
) -> (Vec<String>, String, String) {
    let ordinary_parts = parts.iter().map(|p| usd(p.0, p.1)).collect::<Vec<_>>();
    let ordinary_total = usd(total.0, total.1);
    let ordinary_remaining = usd(remaining.0, remaining.1);
    let values: Option<Vec<_>> = parts
        .iter()
        .map(|p| Some((contextual_ledger(p.0)?, p.1)))
        .collect();
    let (Some(values), Some(total_value), Some(left_value)) = (
        values,
        contextual_ledger(total.0),
        contextual_ledger(remaining.0),
    ) else {
        let (parts, _) = sum_usd(parts, total);
        let [total, remaining] = compare_usd(total, remaining);
        return (parts, total, remaining);
    };
    let raw_sum = values
        .iter()
        .try_fold(0_i128, |sum, p| sum.checked_add(p.0));
    if raw_sum != Some(total_value) {
        let [total, remaining] = compare_usd(total, remaining);
        return (ordinary_parts, total, remaining);
    }
    let correct = |shown: &(Vec<String>, String, String)| {
        let sum = shown
            .0
            .iter()
            .try_fold(0_i128, |sum, p| sum.checked_add(displayed_micros(p)?));
        sum.zip(displayed_micros(&shown.1))
            .zip(displayed_micros(&shown.2))
            .is_some_and(|((sum, total), left)| {
                sum == total && total.cmp(&left) == total_value.cmp(&left_value)
            })
    };
    let ordinary = (ordinary_parts, ordinary_total, ordinary_remaining);
    if correct(&ordinary) {
        return ordinary;
    }
    for precision in 3..=6 {
        let shown = (
            values
                .iter()
                .map(|p| context_micros(*p, precision))
                .collect(),
            context_micros((total_value, total.1), precision),
            context_micros((left_value, remaining.1), precision),
        );
        if correct(&shown) {
            return shown;
        }
    }
    (
        values.iter().map(|p| context_micros(*p, 6)).collect(),
        context_micros((total_value, total.1), 6),
        context_micros((left_value, remaining.1), 6),
    )
}

/// Format a likely estimate with linked reservation and available funds.
/// Ceiling/remaining correction does not depend on estimate precision. Exact
/// ledger estimates may also refine their display without changing authority.
pub fn quote_usd(estimate: f64, reserved: f64, remaining: f64) -> [String; 3] {
    // Affordability is a relationship between the ceiling and available funds.
    // A fractional-micro estimate must never disable that correction.
    let [ceiling, left] = compare_usd((reserved, Rounding::Up), (remaining, Rounding::Down));
    let ordinary = [usd(estimate, Rounding::Nearest), ceiling, left];
    let correct_float = |shown: &[String; 3]| {
        let values: Option<Vec<f64>> = shown
            .iter()
            .map(|s| s.strip_prefix('$')?.parse().ok())
            .collect();
        values.is_some_and(|v| {
            v[0].partial_cmp(&v[1]) == estimate.partial_cmp(&reserved)
                && v[1].partial_cmp(&v[2]) == reserved.partial_cmp(&remaining)
        })
    };
    if correct_float(&ordinary) {
        return ordinary;
    }
    let (Some(e), Some(r), Some(l)) = (
        contextual_ledger(estimate),
        contextual_ledger(reserved),
        contextual_ledger(remaining),
    ) else {
        return ordinary;
    };
    // Adjacent fractional-micro f64 values must not become a manufactured raw
    // equality through conversion. Only exact ledger relations are refinable.
    if e.cmp(&r).is_eq() != (estimate == reserved) || r.cmp(&l).is_eq() != (reserved == remaining) {
        return ordinary;
    }
    let correct = |shown: &[String; 3]| {
        displayed_micros(&shown[0])
            .zip(displayed_micros(&shown[1]))
            .zip(displayed_micros(&shown[2]))
            .is_some_and(|((e_shown, r_shown), l_shown)| {
                e_shown.cmp(&r_shown) == e.cmp(&r) && r_shown.cmp(&l_shown) == r.cmp(&l)
            })
    };
    for precision in 3..=6 {
        let shown = [
            context_micros((e, Rounding::Nearest), precision),
            context_micros((r, Rounding::Up), precision),
            context_micros((l, Rounding::Down), precision),
        ];
        if correct(&shown) {
            return shown;
        }
    }
    [
        context_micros((e, Rounding::Nearest), 6),
        context_micros((r, Rounding::Up), 6),
        context_micros((l, Rounding::Down), 6),
    ]
}

#[cfg(test)]
mod tests {
    use super::{Rounding::*, *};
    #[test]
    fn whole_cents_use_two_decimals() {
        for direction in [Nearest, Up, Down] {
            for (amount, expected) in [
                (0., "$0.00"),
                (0.01, "$0.01"),
                (0.34, "$0.34"),
                (1.25, "$1.25"),
                (150., "$150.00"),
            ] {
                assert_eq!(usd(amount, direction), expected);
            }
        }
    }
    #[test]
    fn ceilings_never_understate_and_remaining_never_overstates() {
        assert_eq!(usd(1.240001, Up), "$1.25");
        assert_eq!(usd(2.329999, Down), "$2.32");
        assert_eq!(usd(1.244999, Nearest), "$1.24");
        assert_eq!(usd(1.245000, Nearest), "$1.25");
        assert_eq!(usd(0.30, Up), "$0.30");
        assert_eq!(usd(0.1 + 0.2, Up), "$0.31");
        assert_eq!(usd(f64::from_bits(1.24_f64.to_bits() + 1), Up), "$1.25");
        assert_eq!(usd(f64::from_bits(1.25_f64.to_bits() - 1), Down), "$1.24");
        assert_eq!(usd(0.29, Down), "$0.29");
    }
    #[test]
    fn subcent_boundaries_keep_two_significant_digits_without_zero() {
        for (amount, nearest, ceiling, remaining) in [
            (1, "$0.000001", "$0.000001", "$0.000001"),
            (12, "$0.000012", "$0.000012", "$0.000012"),
            (999, "$0.0010", "$0.0010", "$0.00099"),
            (1000, "$0.0010", "$0.0010", "$0.0010"),
            (3400, "$0.0034", "$0.0034", "$0.0034"),
            (4999, "$0.0050", "$0.0050", "$0.0049"),
            (5000, "$0.0050", "$0.0050", "$0.0050"),
            (9999, "$0.01", "$0.01", "$0.0099"),
            (10000, "$0.01", "$0.01", "$0.01"),
        ] {
            assert_eq!(micros(amount, Nearest), nearest);
            assert_eq!(micros(amount, Up), ceiling);
            assert_eq!(micros(amount, Down), remaining);
            for direction in [Nearest, Up, Down] {
                assert_eq!(
                    usd(amount as f64 / 1e6, direction),
                    micros(amount, direction)
                );
            }
        }
    }
    #[test]
    fn rounded_displays_are_conservative_across_microdollar_boundaries() {
        for amount in 1..=10_100 {
            let value = f64::from(amount) / 1e6;
            let ceiling: f64 = micros(amount, Up).trim_start_matches('$').parse().unwrap();
            let remaining: f64 = micros(amount, Down)
                .trim_start_matches('$')
                .parse()
                .unwrap();
            assert!(ceiling + 1e-15 >= value, "{amount}: {ceiling}");
            assert!(remaining <= value + 1e-15, "{amount}: {remaining}");
            assert!(ceiling > 0. && remaining > 0.);
        }
    }
    #[test]
    fn tiny_exact_decimal_thresholds_use_a_bounded_nonzero_range() {
        for direction in [Nearest, Up, Down] {
            for value in [1e-100, 1e-120, f64::from_bits(1)] {
                assert_eq!(usd(value, direction), "<$0.000001");
                assert_eq!(usd(-value, direction), ">$-0.000001");
            }
        }
    }
    #[test]
    fn fractional_microdollars_remain_nonzero_and_invalid_is_unavailable() {
        assert_eq!(usd(0.00000012, Nearest), "<$0.000001");
        assert_eq!(usd(1e57, Down), format!("${:.2}", 1e57));
        assert_eq!(micros(u64::MAX, Up), "$18446744073709.56");
        assert_eq!(micros(u64::MAX, Down), "$18446744073709.55");
        assert!(!usd(1e300, Up).contains("inf"));
        assert!(usd(1e300, Up).ends_with(".00"));
        assert_eq!(usd(1.234e-309, Up), "<$0.000001");
        assert_eq!(usd(1.234e-309, Down), "<$0.000001");
        for direction in [Nearest, Up, Down] {
            assert_ne!(usd(0.00000012, direction), "$0.00");
            assert_eq!(usd(f64::NAN, direction), "unavailable");
            assert_eq!(usd(f64::INFINITY, direction), "unavailable");
        }
    }
}

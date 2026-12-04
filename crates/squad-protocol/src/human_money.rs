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
        Rounding::Up => (value + quantum - 1) / quantum,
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
        (1 - exponent) as usize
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
    fn tiny_exact_decimal_thresholds_do_not_round_twice() {
        for direction in [Nearest, Up, Down] {
            for (value, zeros) in [(1e-100, 99), (1e-120, 119)] {
                assert_eq!(usd(value, direction), format!("$0.{}10", "0".repeat(zeros)));
            }
        }
    }
    #[test]
    fn fractional_microdollars_remain_nonzero_and_invalid_is_unavailable() {
        assert_eq!(usd(0.00000012, Nearest), "$0.00000012");
        assert_eq!(usd(1e57, Down), format!("${:.2}", 1e57));
        assert_eq!(micros(u64::MAX, Up), "$18446744073709.56");
        assert_eq!(micros(u64::MAX, Down), "$18446744073709.55");
        assert!(!usd(1e300, Up).contains("inf"));
        assert!(usd(1e300, Up).ends_with(".00"));
        assert_eq!(usd(1.234e-309, Up), format!("$0.{}13", "0".repeat(308)));
        assert_eq!(usd(1.234e-309, Down), format!("$0.{}12", "0".repeat(308)));
        for direction in [Nearest, Up, Down] {
            assert_ne!(usd(0.00000012, direction), "$0.00");
            assert_eq!(usd(f64::NAN, direction), "unavailable");
            assert_eq!(usd(f64::INFINITY, direction), "unavailable");
        }
    }
}

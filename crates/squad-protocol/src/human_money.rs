//! Shared human currency display. Numeric wire values and ledgers stay unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    Nearest,
    Up,
    Down,
}
fn rounded_units(value: i128, quantum: i128, rounding: Rounding) -> i128 {
    let sign = value.signum();
    let value = value.abs();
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
    rounded * sign
}
/// Format exact ledger microdollars, applying direction only to display.
pub fn micros(value: impl Into<i128>, rounding: Rounding) -> String {
    let value = value.into();
    let absolute = value.abs();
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
    let rounded = units * quantum;
    if precision > 2
        && (rounded.abs() >= 10_000 || rounded.abs().to_string().len() > absolute.to_string().len())
    {
        return micros(rounded, rounding);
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
    // At this magnitude every finite f64 is already an integral dollar value.
    // Avoid overflow from multiplying a large finite value by a display scale.
    if value.abs() >= (1_u64 << 52) as f64 {
        return format!("${value:.2}");
    }
    let scaled = value * 1_000_000.;
    let stable = scaled.round();
    if value == stable / 1_000_000.
        && (i64::MIN as f64..i64::MAX as f64).contains(&stable)
        && (stable != 0. || value == 0.)
    {
        return micros(stable as i64, rounding);
    }
    let absolute = value.abs();
    let precision = if absolute == 0. || absolute >= 0.01 {
        2
    } else {
        (-absolute.log10().floor() + 1.) as usize
    };
    // Subnormal inputs need a decimal representation without overflowing the scale.
    if precision > 307 {
        let scientific = format!("{value:e}");
        let Some((mantissa, exponent)) = scientific.split_once('e') else {
            return "unavailable".into();
        };
        let Ok(mantissa) = mantissa.parse::<f64>() else {
            return "unavailable".into();
        };
        let scaled = mantissa * 10.;
        let mut rounded = match rounding {
            Rounding::Nearest => scaled.round(),
            Rounding::Up => scaled.ceil(),
            Rounding::Down => scaled.floor(),
        } / 10.;
        let Ok(mut exponent) = exponent.parse::<i32>() else {
            return "unavailable".into();
        };
        if rounded.abs() >= 10. {
            rounded /= 10.;
            exponent += 1;
        }
        let sign = if rounded.is_sign_negative() { "-" } else { "" };
        let digits = format!("{:.1}", rounded.abs()).replace('.', "");
        let leading = usize::try_from(-exponent - 1).unwrap_or_default();
        return format!("${sign}0.{}{digits}", "0".repeat(leading));
    }
    let scale = 10_f64.powi(precision as i32);
    let scaled = value * scale;
    let mut rounded = match rounding {
        Rounding::Nearest => scaled.round(),
        Rounding::Up => scaled.ceil(),
        Rounding::Down => scaled.floor(),
    } / scale;
    // Multiplication/division can land on the neighboring binary float. Never
    // let that promise less cost or more capacity than the supplied value.
    if rounding == Rounding::Up && rounded < value {
        rounded += scale.recip();
    } else if rounding == Rounding::Down && rounded > value {
        rounded -= scale.recip();
    }
    let final_micros = (rounded * 1_000_000.).round();
    if rounded == final_micros / 1_000_000.
        && (i64::MIN as f64..i64::MAX as f64).contains(&final_micros)
        && (final_micros != 0. || value == 0.)
    {
        return micros(final_micros as i64, rounding);
    }
    let precision = if rounded.abs() >= 0.01 {
        2
    } else {
        (-rounded.abs().log10().floor() + 1.) as usize
    };
    format!("${rounded:.precision$}")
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
    fn fractional_microdollars_remain_nonzero_and_invalid_is_unavailable() {
        assert_eq!(usd(0.00000012, Nearest), "$0.00000012");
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

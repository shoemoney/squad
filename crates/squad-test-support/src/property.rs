//! Shared bounded generators for offline boundary tests.
use proptest::prelude::*;
use serde_json::Value;

/// Keep CI cheap while allowing the standard PROPTEST_CASES override.
pub fn config() -> ProptestConfig {
    config_with_cases(32)
}

/// Preserve each existing property's case budget while honoring explicit overrides.
pub fn config_with_cases(default_cases: u32) -> ProptestConfig {
    let mut config = ProptestConfig::default();
    if std::env::var_os("PROPTEST_CASES").is_none() {
        config.cases = default_cases;
    }
    config
}

pub fn json() -> BoxedStrategy<Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        ".{0,96}".prop_map(Value::String),
    ];
    leaf.prop_recursive(4, 64, 8, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..8).prop_map(Value::Array),
            prop::collection::btree_map("[a-zA-Z_]{0,20}", inner, 0..8)
                .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
    .boxed()
}

/// Insert, truncate or replace bytes at arbitrary boundaries, including UTF-8.
pub fn mutated(seed: &'static [u8]) -> BoxedStrategy<Vec<u8>> {
    (
        0..=seed.len(),
        0..3u8,
        prop::collection::vec(any::<u8>(), 0..64),
    )
        .prop_map(move |(at, operation, bytes)| {
            let mut out = seed.to_vec();
            match operation {
                0 => {
                    out.splice(at..at, bytes);
                }
                1 => out.truncate(at),
                _ => {
                    out.splice(at..(at + bytes.len()).min(out.len()), bytes);
                }
            }
            out
        })
        .boxed()
}

/// Generate declared object fields as well as malformed JSON. This reaches
/// successful serde decoding rather than relying on random key collisions.
pub fn schema_json(schema: Value) -> BoxedStrategy<Value> {
    fn build(node: &Value, root: &Value, depth: usize) -> BoxedStrategy<Value> {
        if depth > 12 {
            return Just(Value::Null).boxed();
        }
        if let Some(reference) = node.get("$ref").and_then(Value::as_str)
            && let Some(target) = reference.strip_prefix('#').and_then(|p| root.pointer(p))
        {
            return build(target, root, depth + 1);
        }
        if let Some(values) = node.get("enum").and_then(Value::as_array)
            && !values.is_empty()
        {
            return prop::sample::select(values.clone()).boxed();
        }
        if let Some(value) = node.get("const") {
            return Just(value.clone()).boxed();
        }
        for key in ["anyOf", "oneOf"] {
            if let Some(branches) = node.get(key).and_then(Value::as_array) {
                let strategies = branches
                    .iter()
                    .map(|n| build(n, root, depth + 1))
                    .collect::<Vec<_>>();
                if !strategies.is_empty() {
                    return prop::strategy::Union::new(strategies).boxed();
                }
            }
        }
        if let Some(kinds) = node.get("type").and_then(Value::as_array) {
            let strategies = kinds
                .iter()
                .map(|kind| {
                    let mut branch = node.clone();
                    branch["type"] = kind.clone();
                    build(&branch, root, depth + 1)
                })
                .collect::<Vec<_>>();
            if !strategies.is_empty() {
                return prop::strategy::Union::new(strategies).boxed();
            }
        }
        let kind = node.get("type").and_then(Value::as_str).unwrap_or("object");
        match kind {
            "null" => Just(Value::Null).boxed(),
            "boolean" => any::<bool>().prop_map(Value::Bool).boxed(),
            "integer" | "number" => {
                let min = node.get("minimum").and_then(Value::as_i64).unwrap_or(0);
                let max = node
                    .get("maximum")
                    .and_then(Value::as_i64)
                    .unwrap_or(100)
                    .max(min);
                (min..=max).prop_map(Value::from).boxed()
            }
            "string" => {
                match node.get("format").and_then(Value::as_str) {
                    Some("uuid") => {
                        return any::<u128>()
                            .prop_map(|n| {
                                let hex = format!("{n:032x}");
                                Value::String(format!(
                                    "{}-{}-{}-{}-{}",
                                    &hex[..8],
                                    &hex[8..12],
                                    &hex[12..16],
                                    &hex[16..20],
                                    &hex[20..]
                                ))
                            })
                            .boxed();
                    }
                    Some("date-time") => {
                        return (0u32..86400)
                            .prop_map(|seconds| {
                                Value::String(format!(
                                    "2026-01-01T{:02}:{:02}:{:02}Z",
                                    seconds / 3600,
                                    seconds / 60 % 60,
                                    seconds % 60
                                ))
                            })
                            .boxed();
                    }
                    _ => {}
                }
                if let Some(pattern) = node.get("pattern").and_then(Value::as_str)
                    && let Ok(strategy) = proptest::string::string_regex(pattern)
                {
                    return strategy.prop_map(Value::String).boxed();
                }
                let min = node
                    .get("minLength")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .min(128) as usize;
                let max = node
                    .get("maxLength")
                    .and_then(Value::as_u64)
                    .unwrap_or(96)
                    .min(128) as usize;
                prop::collection::vec(any::<char>(), min..=max.max(min))
                    .prop_map(|chars| Value::String(chars.into_iter().collect()))
                    .boxed()
            }
            "array" => {
                let min = node
                    .get("minItems")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .min(8) as usize;
                let max = node
                    .get("maxItems")
                    .and_then(Value::as_u64)
                    .unwrap_or(4)
                    .min(8) as usize;
                let item = node
                    .get("items")
                    .map(|n| build(n, root, depth + 1))
                    .unwrap_or_else(json);
                prop::collection::vec(item, min..=max.max(min))
                    .prop_map(Value::Array)
                    .boxed()
            }
            _ => {
                let mut strategy = Just(serde_json::Map::new()).boxed();
                if let Some(fields) = node.get("properties").and_then(Value::as_object) {
                    for (name, field) in fields {
                        let name = name.clone();
                        strategy = (strategy, build(field, root, depth + 1))
                            .prop_map(move |(mut map, value)| {
                                map.insert(name.clone(), value);
                                map
                            })
                            .boxed();
                    }
                }
                strategy.prop_map(Value::Object).boxed()
            }
        }
    }
    build(&schema, &schema, 0)
}

/// A generous shared-host smoke check: 16x input may cost at most 64x time,
/// plus 5ms scheduler noise. Use the fastest of three batches to reduce noise.
/// This catches sustained quadratic growth, not a hard real-time guarantee.
pub fn assert_linear(mut operation: impl FnMut(usize), small: usize) {
    use std::time::{Duration, Instant};
    fn sample(operation: &mut impl FnMut(usize), size: usize) -> Duration {
        (0..3)
            .map(|_| {
                let start = Instant::now();
                for _ in 0..3 {
                    operation(size);
                }
                start.elapsed()
            })
            .min()
            .unwrap()
    }
    operation(small); // warm caches before measuring
    let baseline = sample(&mut operation, small);
    let scaled = sample(&mut operation, small * 16);
    assert!(
        scaled <= baseline * 64 + Duration::from_millis(5),
        "superlinear growth: {small} bytes {baseline:?}; {} bytes {scaled:?}",
        small * 16
    );
}

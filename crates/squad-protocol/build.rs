//! Generate dispatch selectors from the packaged catalog policy, never a second Rust list.
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=src/catalog-policy.json");
    let policy: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("src/catalog-policy.json").unwrap()).unwrap();
    let mut out = String::new();
    out += &format!(
        "pub const DEFAULT_FREE_JUDGE:&str={:?};\n",
        policy["free_judge"].as_str().unwrap()
    );
    let paid = policy["paid_defaults"].as_array().unwrap();
    out += &format!("pub const DEFAULT_MODELS:[(&str,&str);{}]=[", paid.len());
    for row in paid {
        out += &format!(
            "({:?},{:?}),",
            row[0].as_str().unwrap(),
            row[1].as_str().unwrap()
        );
    }
    out += "];\n";
    out += "pub const FREE_MODELS:&[Candidate]=&[";
    for row in policy["free_candidates"].as_array().unwrap() {
        out += &format!(
            "Candidate{{nick:{:?},model:{:?},note:Some({:?})}},",
            row["nick"].as_str().unwrap(),
            row["model"].as_str().unwrap(),
            row["note"].as_str().unwrap()
        );
    }
    out += "];\n";
    for (key, name) in [("notes", "PICKER_NOTES"), ("replacements", "REPLACEMENTS")] {
        out += &format!("pub const {name}:&[(&str,&str)]=&[");
        for (id, value) in policy[key].as_object().unwrap() {
            out += &format!("({id:?},{:?}),", value.as_str().unwrap());
        }
        out += "];\n";
    }
    for (key, name) in [
        ("search_model_prefixes", "SEARCH_MODEL_PREFIXES"),
        ("bounded_search_models", "BOUNDED_SEARCH_MODELS"),
    ] {
        out += &format!("pub const {name}:&[&str]=&[");
        for value in policy[key].as_array().unwrap() {
            out += &format!("{:?},", value.as_str().unwrap());
        }
        out += "];\n";
    }
    out += &format!(
        "pub const UNKNOWN_ALIAS_RESERVATION_USD:f64={:?};\n",
        policy["unknown_alias_reservation_usd"].as_f64().unwrap()
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog_policy.rs"),
        out,
    )
    .unwrap();
}

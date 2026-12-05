use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let directory = root.join("migrations");
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut migrations = Vec::new();
    for entry in fs::read_dir(&directory).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if !entry.file_type().unwrap().is_file() || path.extension().is_none_or(|ext| ext != "sql")
        {
            continue;
        }
        let filename = entry
            .file_name()
            .into_string()
            .expect("migration names must be UTF-8");
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let version: i64 = stem
            .split('_')
            .next()
            .unwrap()
            .parse()
            .expect("SQL migrations must be numbered");
        assert!(version > 0, "migration versions must be positive");
        println!("cargo:rerun-if-changed={}", path.display());
        migrations.push((version, filename));
    }
    migrations.sort();
    assert!(
        migrations.windows(2).all(|pair| pair[0].0 != pair[1].0),
        "duplicate migration version"
    );
    let mut generated = String::from("const NUMBERED_MIGRATIONS: &[(i64, &str)] = &[\n");
    for (version, filename) in migrations {
        generated.push_str(&format!(
            "({version}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))),\n",
            format!("/migrations/{filename}")
        ));
    }
    generated.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("migrations.rs"),
        generated,
    )
    .unwrap();
}

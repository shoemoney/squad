//! The release feature table is checked independently of network/build artifacts.
#[test]
fn every_mcp_data_surface_has_a_feature_row() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new("python3")
        .arg(root.join("scripts/e2e/inventory_mcp_data.py"))
        .arg("--check")
        .output()
        .expect("python3 is required for the MCP/data inventory gate");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

use std::{path::Path, process::Command};

// D95: workspace dev dependencies must not conceal normal dependency leakage.
#[test]
fn consumers_do_not_inherit_serde_json_behavior_features() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/consumer/Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--locked",
            "--all-features",
            "-e",
            "features,normal",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .expect("cargo tree");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).expect("feature tree");
    for feature in ["preserve_order", "float_roundtrip", "unbounded_depth"] {
        assert!(
            !tree.contains(&format!("serde_json feature \"{feature}\"")),
            "{tree}"
        );
    }
}

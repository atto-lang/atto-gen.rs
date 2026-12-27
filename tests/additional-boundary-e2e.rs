//! Boundary honesty tests: atto-gen is a reserved, unimplemented
//! extraction boundary. These tests pin that contract so a future
//! implementation cannot land silently without flipping the flag.
use std::path::Path;

#[test]
fn implementation_flag_is_explicitly_false() {
    assert!(
        !atto_gen_core::IMPLEMENTED,
        "atto-gen must stay unimplemented until qualified"
    );
}

#[test]
fn packaging_descriptors_admit_they_are_not_operational() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cli = std::fs::read_to_string(root.join(".atto.cli.toml")).unwrap();
    assert!(cli.contains("not operational"), "{cli}");
    assert!(cli.contains("name = \"atto-gen\""));
    let mcp = std::fs::read_to_string(root.join(".atto.mcp.toml")).unwrap();
    assert!(mcp.contains("status = \"unimplemented\""), "{mcp}");
    assert!(mcp.contains("not an executable MCP registration"), "{mcp}");
}

#[test]
fn scaffold_layout_is_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in [
        "src", "cli", "mcp", "agent", "web", "proto", "formal", "tests",
    ] {
        assert!(root.join(dir).is_dir(), "missing directory: {dir}");
    }
    for file in [
        "Cargo.toml",
        ".atto.cli.toml",
        ".atto.mcp.toml",
        "README.md",
    ] {
        assert!(root.join(file).is_file(), "missing file: {file}");
    }
}

use mcp_markdown_bible_enricher::config::{Config, format_obsidian_link};

#[test]
fn load_config_from_parses_defaults_and_overrides() {
    use mcp_markdown_bible_enricher::config::load_config_from;
    use std::{ffi::OsString, path::PathBuf};

    let defaults = load_config_from(|_| None);
    assert_eq!(defaults, Config::default());

    let custom = load_config_from(|key| match key {
        "BIBLE_VERSION" => Some(OsString::from("ESV")),
        "OBSIDIAN_FORMAT" => Some(OsString::from("[[{abbrev} {chapter}:{verse}]]")),
        "INCLUDE_OBSIDIAN_LINKS" => Some(OsString::from("false")),
        "BIBLE_ALLOWED_ROOTS" => Some(OsString::from("/tmp/vault:/tmp/notes")),
        _ => None,
    });
    assert_eq!(custom.bible_version, "ESV");
    assert_eq!(custom.obsidian_format, "[[{abbrev} {chapter}:{verse}]]");
    assert!(!custom.include_obsidian_links);
    assert_eq!(
        custom.allowed_roots,
        vec![PathBuf::from("/tmp/vault"), PathBuf::from("/tmp/notes")]
    );
}

#[test]
fn default_config_values() {
    let config = Config::default();
    assert_eq!(config.bible_version, "NRSVCE");
    assert_eq!(config.obsidian_format, "[[{abbrev}-{chapter2}#v{verse}]]");
    assert!(config.include_obsidian_links);
    assert!(config.allowed_roots.is_empty());
}

#[test]
fn resolve_allowed_path_enforces_absolute_null_and_roots() {
    use mcp_markdown_bible_enricher::server::resolve_allowed_path;
    use std::path::PathBuf;

    assert!(resolve_allowed_path("relative/file.md", &[], false).is_err());
    assert!(resolve_allowed_path("/tmp/bad\0file.md", &[], false).is_err());

    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let allowed = root.path().join("note.md");
    std::fs::write(&allowed, "John 3:16").unwrap();

    // No allowlist: absolute path passes through
    assert!(resolve_allowed_path(allowed.to_str().unwrap(), &[], true).is_ok());

    let roots = vec![root.path().to_path_buf()];
    // Existing input inside root
    assert!(resolve_allowed_path(allowed.to_str().unwrap(), &roots, true).is_ok());
    // New output inside root
    let new_out = root.path().join("out.md");
    assert!(resolve_allowed_path(new_out.to_str().unwrap(), &roots, false).is_ok());
    // Existing output inside root
    assert!(resolve_allowed_path(allowed.to_str().unwrap(), &roots, false).is_ok());
    // Outside root rejected
    let outside = other.path().join("secret.md");
    std::fs::write(&outside, "secret").unwrap();
    assert!(resolve_allowed_path(outside.to_str().unwrap(), &roots, true).is_err());
    assert!(resolve_allowed_path(outside.to_str().unwrap(), &roots, false).is_err());
    // Nonexistent input rejected
    assert!(resolve_allowed_path(new_out.to_str().unwrap(), &roots, true).is_err());
    // Output under nonexistent parent directory rejected
    let missing_parent = root.path().join("no_such_dir").join("out.md");
    assert!(resolve_allowed_path(missing_parent.to_str().unwrap(), &roots, false).is_err());
    // Root path has no file name
    assert!(resolve_allowed_path("/", &roots, false).is_err());
    // Misconfigured root fails closed
    let bad_roots = vec![PathBuf::from("/nonexistent/allowed/root")];
    assert!(resolve_allowed_path(allowed.to_str().unwrap(), &bad_roots, true).is_err());
}

#[test]
fn format_obsidian_link_default_template() {
    assert_eq!(
        format_obsidian_link("Matt", 5, 3, "[[{abbrev}-{chapter2}#v{verse}]]"),
        "[[Matt-05#v3]]"
    );
}

#[test]
fn format_obsidian_link_zero_padded_chapter() {
    assert_eq!(
        format_obsidian_link("Gen", 1, 1, "[[{abbrev}-{chapter2}#v{verse}]]"),
        "[[Gen-01#v1]]"
    );
    assert_eq!(
        format_obsidian_link("Gen", 12, 1, "[[{abbrev}-{chapter2}#v{verse}]]"),
        "[[Gen-12#v1]]"
    );
    assert_eq!(
        format_obsidian_link("Ps", 119, 1, "[[{abbrev}-{chapter2}#v{verse}]]"),
        "[[Ps-119#v1]]"
    );
}

#[test]
fn format_obsidian_link_unpadded_chapter() {
    assert_eq!(
        format_obsidian_link("Matt", 5, 3, "[[{abbrev} {chapter}:{verse}]]"),
        "[[Matt 5:3]]"
    );
}

#[test]
fn format_obsidian_link_nested_structure() {
    assert_eq!(
        format_obsidian_link("John", 3, 16, "[[Bible/{abbrev}/{chapter}#v{verse}]]"),
        "[[Bible/John/3#v16]]"
    );
}

#[test]
fn format_obsidian_link_multiple_placeholders() {
    assert_eq!(
        format_obsidian_link(
            "Rom",
            8,
            28,
            "[[{abbrev}]] chapter {chapter} verse {verse} ({chapter2})"
        ),
        "[[Rom]] chapter 8 verse 28 (08)"
    );
}

#[test]
fn format_obsidian_link_partial_templates() {
    assert_eq!(
        format_obsidian_link("Matt", 5, 3, "[[{abbrev}]]"),
        "[[Matt]]"
    );
    assert_eq!(
        format_obsidian_link("Matt", 5, 3, "[[Chapter {chapter}]]"),
        "[[Chapter 5]]"
    );
}

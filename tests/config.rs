use mcp_markdown_bible_enricher::config::{Config, format_obsidian_link};

#[test]
fn default_config_values() {
    let config = Config::default();
    assert_eq!(config.bible_version, "NRSVCE");
    assert_eq!(config.obsidian_format, "[[{abbrev}-{chapter2}#v{verse}]]");
    assert!(config.include_obsidian_links);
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

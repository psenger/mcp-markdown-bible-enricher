//! Configuration for Bible Enrichment MCP Server.
//! Can be customized via environment variables.

use std::{env, path::PathBuf};

pub const DEFAULT_BIBLE_VERSION: &str = "NRSVCE";
pub const DEFAULT_OBSIDIAN_FORMAT: &str = "[[{abbrev}-{chapter2}#v{verse}]]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub bible_version: String,
    pub obsidian_format: String,
    pub include_obsidian_links: bool,
    pub allowed_roots: Vec<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bible_version: DEFAULT_BIBLE_VERSION.to_owned(),
            obsidian_format: DEFAULT_OBSIDIAN_FORMAT.to_owned(),
            include_obsidian_links: true,
            allowed_roots: Vec::new(),
        }
    }
}

/// Load configuration from environment variables with sensible defaults.
pub fn load_config() -> Config {
    let bible_version = env::var("BIBLE_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_BIBLE_VERSION.to_owned());

    let obsidian_format = env::var("OBSIDIAN_FORMAT")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_OBSIDIAN_FORMAT.to_owned());

    let include_obsidian_links = env::var("INCLUDE_OBSIDIAN_LINKS")
        .map(|v| v != "false")
        .unwrap_or(true);

    let allowed_roots = env::var_os("BIBLE_ALLOWED_ROOTS")
        .map(|val| {
            env::split_paths(&val)
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default();

    Config {
        bible_version,
        obsidian_format,
        include_obsidian_links,
        allowed_roots,
    }
}

/// Format an Obsidian link using the configured template.
///
/// Available placeholders: `{abbrev}`, `{chapter}`, `{chapter2}`, `{verse}`.
/// `{chapter2}` is zero-padded to 2 digits.
pub fn format_obsidian_link(abbrev: &str, chapter: u32, verse: u32, format: &str) -> String {
    let chapter2 = format!("{chapter:02}");
    let chapter_str = chapter.to_string();
    let verse_str = verse.to_string();

    format
        .replace("{abbrev}", abbrev)
        .replace("{chapter2}", &chapter2)
        .replace("{chapter}", &chapter_str)
        .replace("{verse}", &verse_str)
}

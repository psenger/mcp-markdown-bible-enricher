//! Deterministic regex-based Markdown enrichment for Bible and CCC references.

use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use crate::{
    books::{lookup_book, single_chapter_books},
    config::{Config, format_obsidian_link, load_config},
};

const BG_PREFIX: &str = "https://www.biblegateway.com/passage/?search=";
const CCC_PREFIX: &str = "https://www.catholiccrossreference.online/catechism/#!/search/";

const BOOK_NAMES: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numbers",
    "Deuteronomy",
    "Joshua",
    "Judges",
    "Ruth",
    "Samuel",
    "Kings",
    "Chronicles",
    "Ezra",
    "Nehemiah",
    "Tobit",
    "Judith",
    "Esther",
    "Maccabees",
    "Job",
    "Psalms?",
    "Proverbs",
    "Ecclesiastes",
    "Song of Solomon",
    "Song of Songs",
    r"Wisdom(?:\s+of\s+Ben\s+Sira)?",
    "Sirach",
    "Ecclesiasticus",
    "Isaiah",
    "Jeremiah",
    "Lamentations",
    "Baruch",
    "Ezekiel",
    "Daniel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadiah",
    "Jonah",
    "Micah",
    "Nahum",
    "Habakkuk",
    "Zephaniah",
    "Haggai",
    "Zechariah",
    "Malachi",
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "Thessalonians",
    "Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "Peter",
    "Jude",
    "Revelation",
];

static DEFAULT_CONFIG: LazyLock<Config> = LazyLock::new(load_config);

static BOOK_PATTERN: LazyLock<String> = LazyLock::new(|| BOOK_NAMES.join("|"));

static BACKTICK_BIBLE_RE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(
        r"(?i)`((?:[123]\s)?(?:{}))\s+(\d+\s*[:\.]\s*\d+(?:\s*[-\u{{2013}}]\s*\d+)?(?:\s*,\s*(?:\d+\s*[:\.]\s*)?\d+(?:\s*[-\u{{2013}}]\s*\d+)?)*)\s*:?\s*`",
        *BOOK_PATTERN
    );
    Regex::new(&pattern).expect("BACKTICK_BIBLE_RE must compile")
});

static BIBLE_REF_RE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(
        r"(?i)(?<![\[])\b((?:[123]\s)?(?:{}))\s+(\d+\s*[:\.]\s*\d+(?:\s*[-\u{{2013}}]\s*\d+)?(?:\s*,\s*(?:\d+\s*[:\.]\s*)?\d+(?:\s*[-\u{{2013}}]\s*\d+)?)*)(?![^\[]*\]\()",
        *BOOK_PATTERN
    );
    Regex::new(&pattern).expect("BIBLE_REF_RE must compile")
});

static SINGLE_CHAPTER_REF_RE: LazyLock<Regex> = LazyLock::new(|| {
    let single_pattern = single_chapter_books().join("|");
    let pattern = format!(
        r"(?i)(?<![\[])\b({single_pattern})\s+(\d+(?:\s*[-\u{{2013}}]\s*\d+)?)(?!\d)(?![^\[]*\]\()"
    );
    Regex::new(&pattern).expect("SINGLE_CHAPTER_REF_RE must compile")
});

static BARE_CHAPTER_REF_RE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(
        r"(?i)(?<![\[])\b((?:[123]\s)?(?:{}))\s+(\d+)(?!\d)(?![^\[]*\]\()",
        *BOOK_PATTERN
    );
    Regex::new(&pattern).expect("BARE_CHAPTER_REF_RE must compile")
});

static CCC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?<!\[)\bCCC\s+(\d+(?:\s*[-\u{2013}]\s*\d+)?(?:\s*,\s*\d+(?:\s*[-\u{2013}]\s*\d+)?)*)",
    )
    .expect("CCC_RE must compile")
});

static CV_PART_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d+)\s*[:.]\s*(\d+)(?:\s*[-\u{2013}]\s*(\d+))?$")
        .expect("CV_PART_RE must compile")
});

static V_PART_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d+)(?:\s*[-\u{2013}]\s*(\d+))?$").expect("V_PART_RE must compile")
});

static RANGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+)\s*[-\u{2013}]\s*(\d+)$").expect("RANGE_RE must compile"));

static FRONTMATTER_CLOSE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\n(---|\.\.\.)(\r?\n|$)").expect("FRONTMATTER_CLOSE_RE must compile")
});

static WHITESPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+").expect("WHITESPACE_RE must compile"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VerseRef {
    chapter: u32,
    start_verse: u32,
    end_verse: Option<u32>,
}

/// Percent-encode a string matching JavaScript's `encodeURIComponent`.
/// Unescaped characters: `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unescaped = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unescaped {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_upper(byte >> 4));
            out.push(hex_upper(byte & 0x0f));
        }
    }
    out
}

fn hex_upper(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => unreachable!(),
    }
}

fn collapse_whitespace(input: &str) -> String {
    WHITESPACE_RE.replace_all(input, " ").trim().to_owned()
}

fn bible_gateway_url(reference: &str, bible_version: &str) -> String {
    format!(
        "{BG_PREFIX}{}&version={bible_version}",
        encode_uri_component(reference)
    )
}

fn obsidian_link(
    abbrev: &str,
    chapter: u32,
    verse: u32,
    single_chapter: bool,
    obsidian_format: &str,
) -> String {
    if single_chapter && chapter != 1 {
        return format!("[[{abbrev}#v{verse}]]");
    }
    format_obsidian_link(abbrev, chapter, verse, obsidian_format)
}

fn obsidian_span(
    abbrev: &str,
    chapter: u32,
    start_verse: u32,
    end_verse: Option<u32>,
    single_chapter: bool,
    obsidian_format: &str,
) -> String {
    let start = obsidian_link(
        abbrev,
        chapter,
        start_verse,
        single_chapter,
        obsidian_format,
    );
    if let Some(end_v) = end_verse
        && end_v != start_verse
    {
        let end = obsidian_link(abbrev, chapter, end_v, single_chapter, obsidian_format);
        return format!("{start} - {end}");
    }
    start
}

/// Parse a chapter:verse string like `"16:1, 16:4-13"` into `Vec<VerseRef>`.
fn parse_chapter_verse(raw: &str) -> Vec<VerseRef> {
    let mut refs = Vec::new();
    let mut last_chapter = 0u32;

    for part in raw.split(',') {
        let part = part.trim();
        if let Ok(Some(caps)) = CV_PART_RE.captures(part) {
            if let (Ok(ch), Ok(sv)) = (caps[1].parse::<u32>(), caps[2].parse::<u32>()) {
                last_chapter = ch;
                let end_verse = caps.get(3).and_then(|m| m.as_str().parse::<u32>().ok());
                refs.push(VerseRef {
                    chapter: ch,
                    start_verse: sv,
                    end_verse,
                });
            }
            continue;
        }

        if last_chapter > 0
            && let Ok(Some(caps)) = V_PART_RE.captures(part)
            && let Ok(sv) = caps[1].parse::<u32>()
        {
            let end_verse = caps.get(2).and_then(|m| m.as_str().parse::<u32>().ok());
            refs.push(VerseRef {
                chapter: last_chapter,
                start_verse: sv,
                end_verse,
            });
        }
    }

    refs
}

fn enrich_bible_ref(full_book: &str, chapter_verse_raw: &str, config: &Config) -> String {
    let clean_ref = collapse_whitespace(&format!("{full_book} {chapter_verse_raw}"));
    let Some(book_info) = lookup_book(full_book) else {
        return clean_ref;
    };

    let bg_url = bible_gateway_url(&clean_ref, &config.bible_version);
    let bg_link = format!("[{clean_ref}]({bg_url})");

    if !config.include_obsidian_links {
        return bg_link;
    }

    let refs = parse_chapter_verse(chapter_verse_raw);
    if refs.is_empty() {
        return bg_link;
    }

    let obs_links: Vec<String> = refs
        .into_iter()
        .map(|r| {
            obsidian_span(
                book_info.abbrev,
                r.chapter,
                r.start_verse,
                r.end_verse,
                book_info.single_chapter,
                &config.obsidian_format,
            )
        })
        .collect();

    format!("{bg_link} ( {} )", obs_links.join(" , "))
}

fn enrich_single_chapter_bible_ref(book_name: &str, verse_raw: &str, config: &Config) -> String {
    let Some(book_info) = lookup_book(book_name) else {
        return format!("{book_name} {verse_raw}");
    };

    let verse = verse_raw.trim();
    let bg_ref = format!("{book_name} 1:{verse}");
    let bg_url = bible_gateway_url(&bg_ref, &config.bible_version);
    let display_text = format!("{book_name} {verse}");
    let bg_link = format!("[{display_text}]({bg_url})");

    if !config.include_obsidian_links {
        return bg_link;
    }

    let obs_link = if let Ok(Some(caps)) = RANGE_RE.captures(verse) {
        let start_verse: u32 = caps[1].parse().unwrap_or(0);
        let end_verse: u32 = caps[2].parse().unwrap_or(0);
        format!(
            "[[{}#v{start_verse}]] - [[{}#v{end_verse}]]",
            book_info.abbrev, book_info.abbrev
        )
    } else {
        let verse_num: u32 = verse.parse().unwrap_or(0);
        format!("[[{}#v{verse_num}]]", book_info.abbrev)
    };

    format!("{bg_link} ( {obs_link} )")
}

fn enrich_bare_chapter_ref(full_book: &str, chapter_raw: &str, config: &Config) -> String {
    let clean_ref = collapse_whitespace(&format!("{full_book} {chapter_raw}"));
    let Some(book_info) = lookup_book(full_book) else {
        return clean_ref;
    };

    let chapter: u32 = chapter_raw.trim().parse().unwrap_or(0);
    let bg_url = bible_gateway_url(&clean_ref, &config.bible_version);
    let bg_link = format!("[{clean_ref}]({bg_url})");

    if !config.include_obsidian_links {
        return bg_link;
    }

    format!("{bg_link} ( [[{}-{chapter:02}]] )", book_info.abbrev)
}

fn enrich_ccc_ref(numbers_raw: &str) -> String {
    let display = format!("CCC {numbers_raw}");
    let url_param = WHITESPACE_RE.replace_all(numbers_raw, "%20");
    format!("[{display}]({CCC_PREFIX}{url_param})")
}

/// Split a document into YAML frontmatter and body.
///
/// Frontmatter is the `---` delimited block at the very start of the document.
/// The closing delimiter may be `---` or `...` (both valid YAML end markers).
fn split_frontmatter(text: &str) -> (&str, &str) {
    if !text.starts_with("---") {
        return ("", text);
    }
    let rest = &text[3..];
    let Ok(Some(close_match)) = FRONTMATTER_CLOSE_RE.find(rest) else {
        return ("", text);
    };
    let end_index = 3 + close_match.end();
    (&text[..end_index], &text[end_index..])
}

/// Enrich Markdown using the process-level configuration loaded from environment variables.
pub fn enrich_markdown(markdown: &str) -> String {
    enrich_markdown_with_config(markdown, &DEFAULT_CONFIG)
}

/// Enrich Markdown using an explicit `Config`.
///
/// Pass ordering is fixed and load-bearing:
/// 1. `BACKTICK_BIBLE_RE` — backtick-wrapped refs like `` `1 Samuel 16:1:` ``
/// 2. `BIBLE_REF_RE` — plain-text `chapter:verse` refs not already inside a link
/// 3. `SINGLE_CHAPTER_REF_RE` — bare-verse refs for single-chapter books (`Jude 9`)
/// 4. `BARE_CHAPTER_REF_RE` — bare chapter refs (`Isaiah 53`, `Psalm 91`)
/// 5. `CCC_RE` — Catechism refs (`CCC 528`, `CCC 528-530, 610-612`)
pub fn enrich_markdown_with_config(markdown: &str, config: &Config) -> String {
    let (frontmatter, body) = split_frontmatter(markdown);

    // 1. Backtick-wrapped Bible references
    let result = BACKTICK_BIBLE_RE.replace_all(body, |caps: &Captures<'_, str>| {
        enrich_bible_ref(&caps[1], caps[2].trim(), config)
    });

    // 2. Plain-text chapter:verse Bible references
    let result = BIBLE_REF_RE.replace_all(&result, |caps: &Captures<'_, str>| {
        enrich_bible_ref(&caps[1], caps[2].trim(), config)
    });

    // 2b. Single-chapter book bare-verse references
    let result = SINGLE_CHAPTER_REF_RE.replace_all(&result, |caps: &Captures<'_, str>| {
        enrich_single_chapter_bible_ref(&caps[1], caps[2].trim(), config)
    });

    // 2c. Bare chapter references
    let result = BARE_CHAPTER_REF_RE.replace_all(&result, |caps: &Captures<'_, str>| {
        enrich_bare_chapter_ref(&caps[1], caps[2].trim(), config)
    });

    // 3. CCC references
    let result = CCC_RE.replace_all(&result, |caps: &Captures<'_, str>| {
        enrich_ccc_ref(caps[1].trim())
    });

    if frontmatter.is_empty() {
        result.into_owned()
    } else {
        let mut combined = String::with_capacity(frontmatter.len() + result.len());
        combined.push_str(frontmatter);
        combined.push_str(&result);
        combined
    }
}

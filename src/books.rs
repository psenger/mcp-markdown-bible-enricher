//! Complete mapping of Bible book names to Obsidian wiki-link abbreviations.
//! Based on the user's Obsidian vault naming convention.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookInfo {
    /// Abbreviation used in Obsidian wiki-links (e.g. `"Gen"`, `"1 Sam"`).
    pub abbrev: &'static str,
    /// True for books with only 1 chapter (Obadiah, Philemon, 2 John, 3 John, Jude).
    pub single_chapter: bool,
}

/// All 73 Catholic Bible books plus alternative names.
/// Keys are lowercase.
pub const BOOK_MAP: &[(&str, BookInfo)] = &[
    // --- Old Testament ---
    (
        "genesis",
        BookInfo {
            abbrev: "Gen",
            single_chapter: false,
        },
    ),
    (
        "exodus",
        BookInfo {
            abbrev: "Exod",
            single_chapter: false,
        },
    ),
    (
        "leviticus",
        BookInfo {
            abbrev: "Lev",
            single_chapter: false,
        },
    ),
    (
        "numbers",
        BookInfo {
            abbrev: "Num",
            single_chapter: false,
        },
    ),
    (
        "deuteronomy",
        BookInfo {
            abbrev: "Deut",
            single_chapter: false,
        },
    ),
    (
        "joshua",
        BookInfo {
            abbrev: "Josh",
            single_chapter: false,
        },
    ),
    (
        "judges",
        BookInfo {
            abbrev: "Judg",
            single_chapter: false,
        },
    ),
    (
        "ruth",
        BookInfo {
            abbrev: "Ruth",
            single_chapter: false,
        },
    ),
    (
        "1 samuel",
        BookInfo {
            abbrev: "1 Sam",
            single_chapter: false,
        },
    ),
    (
        "2 samuel",
        BookInfo {
            abbrev: "2 Sam",
            single_chapter: false,
        },
    ),
    (
        "1 kings",
        BookInfo {
            abbrev: "1 Kings",
            single_chapter: false,
        },
    ),
    (
        "2 kings",
        BookInfo {
            abbrev: "2 Kings",
            single_chapter: false,
        },
    ),
    (
        "1 chronicles",
        BookInfo {
            abbrev: "1 Chron",
            single_chapter: false,
        },
    ),
    (
        "2 chronicles",
        BookInfo {
            abbrev: "2 Chron",
            single_chapter: false,
        },
    ),
    (
        "ezra",
        BookInfo {
            abbrev: "Ezr",
            single_chapter: false,
        },
    ),
    (
        "nehemiah",
        BookInfo {
            abbrev: "Neh",
            single_chapter: false,
        },
    ),
    (
        "tobit",
        BookInfo {
            abbrev: "Tob",
            single_chapter: false,
        },
    ),
    (
        "judith",
        BookInfo {
            abbrev: "Jdt",
            single_chapter: false,
        },
    ),
    (
        "esther",
        BookInfo {
            abbrev: "Esth",
            single_chapter: false,
        },
    ),
    (
        "1 maccabees",
        BookInfo {
            abbrev: "1 Macc",
            single_chapter: false,
        },
    ),
    (
        "2 maccabees",
        BookInfo {
            abbrev: "2 Macc",
            single_chapter: false,
        },
    ),
    (
        "job",
        BookInfo {
            abbrev: "Job",
            single_chapter: false,
        },
    ),
    (
        "psalm",
        BookInfo {
            abbrev: "Ps",
            single_chapter: false,
        },
    ),
    (
        "psalms",
        BookInfo {
            abbrev: "Ps",
            single_chapter: false,
        },
    ),
    (
        "proverbs",
        BookInfo {
            abbrev: "Prov",
            single_chapter: false,
        },
    ),
    (
        "ecclesiastes",
        BookInfo {
            abbrev: "Eccles",
            single_chapter: false,
        },
    ),
    (
        "song of solomon",
        BookInfo {
            abbrev: "Song",
            single_chapter: false,
        },
    ),
    (
        "song of songs",
        BookInfo {
            abbrev: "Song",
            single_chapter: false,
        },
    ),
    (
        "wisdom",
        BookInfo {
            abbrev: "Wis",
            single_chapter: false,
        },
    ),
    (
        "sirach",
        BookInfo {
            abbrev: "Sir",
            single_chapter: false,
        },
    ),
    (
        "wisdom of ben sira",
        BookInfo {
            abbrev: "Sir",
            single_chapter: false,
        },
    ),
    (
        "ecclesiasticus",
        BookInfo {
            abbrev: "Sir",
            single_chapter: false,
        },
    ),
    (
        "isaiah",
        BookInfo {
            abbrev: "Isa",
            single_chapter: false,
        },
    ),
    (
        "jeremiah",
        BookInfo {
            abbrev: "Jer",
            single_chapter: false,
        },
    ),
    (
        "lamentations",
        BookInfo {
            abbrev: "Lam",
            single_chapter: false,
        },
    ),
    (
        "baruch",
        BookInfo {
            abbrev: "Bar",
            single_chapter: false,
        },
    ),
    (
        "ezekiel",
        BookInfo {
            abbrev: "Ezek",
            single_chapter: false,
        },
    ),
    (
        "daniel",
        BookInfo {
            abbrev: "Dan",
            single_chapter: false,
        },
    ),
    (
        "hosea",
        BookInfo {
            abbrev: "Hos",
            single_chapter: false,
        },
    ),
    (
        "joel",
        BookInfo {
            abbrev: "Joel",
            single_chapter: false,
        },
    ),
    (
        "amos",
        BookInfo {
            abbrev: "Am",
            single_chapter: false,
        },
    ),
    (
        "obadiah",
        BookInfo {
            abbrev: "Obad",
            single_chapter: true,
        },
    ),
    (
        "jonah",
        BookInfo {
            abbrev: "Jonah",
            single_chapter: false,
        },
    ),
    (
        "micah",
        BookInfo {
            abbrev: "Micah",
            single_chapter: false,
        },
    ),
    (
        "nahum",
        BookInfo {
            abbrev: "Nah",
            single_chapter: false,
        },
    ),
    (
        "habakkuk",
        BookInfo {
            abbrev: "Hab",
            single_chapter: false,
        },
    ),
    (
        "zephaniah",
        BookInfo {
            abbrev: "Zeph",
            single_chapter: false,
        },
    ),
    (
        "haggai",
        BookInfo {
            abbrev: "Hag",
            single_chapter: false,
        },
    ),
    (
        "zechariah",
        BookInfo {
            abbrev: "Zech",
            single_chapter: false,
        },
    ),
    (
        "malachi",
        BookInfo {
            abbrev: "Mal",
            single_chapter: false,
        },
    ),
    // --- New Testament ---
    (
        "matthew",
        BookInfo {
            abbrev: "Matt",
            single_chapter: false,
        },
    ),
    (
        "mark",
        BookInfo {
            abbrev: "Mark",
            single_chapter: false,
        },
    ),
    (
        "luke",
        BookInfo {
            abbrev: "Luke",
            single_chapter: false,
        },
    ),
    (
        "john",
        BookInfo {
            abbrev: "John",
            single_chapter: false,
        },
    ),
    (
        "acts",
        BookInfo {
            abbrev: "Acts",
            single_chapter: false,
        },
    ),
    (
        "romans",
        BookInfo {
            abbrev: "Rom",
            single_chapter: false,
        },
    ),
    (
        "1 corinthians",
        BookInfo {
            abbrev: "1 Cor",
            single_chapter: false,
        },
    ),
    (
        "2 corinthians",
        BookInfo {
            abbrev: "2 Cor",
            single_chapter: false,
        },
    ),
    (
        "galatians",
        BookInfo {
            abbrev: "Gal",
            single_chapter: false,
        },
    ),
    (
        "ephesians",
        BookInfo {
            abbrev: "Ephes",
            single_chapter: false,
        },
    ),
    (
        "philippians",
        BookInfo {
            abbrev: "Phil",
            single_chapter: false,
        },
    ),
    (
        "colossians",
        BookInfo {
            abbrev: "Col",
            single_chapter: false,
        },
    ),
    (
        "1 thessalonians",
        BookInfo {
            abbrev: "1 Thess",
            single_chapter: false,
        },
    ),
    (
        "2 thessalonians",
        BookInfo {
            abbrev: "2 Thess",
            single_chapter: false,
        },
    ),
    (
        "1 timothy",
        BookInfo {
            abbrev: "1 Tim",
            single_chapter: false,
        },
    ),
    (
        "2 timothy",
        BookInfo {
            abbrev: "2 Tim",
            single_chapter: false,
        },
    ),
    (
        "titus",
        BookInfo {
            abbrev: "Titus",
            single_chapter: false,
        },
    ),
    (
        "philemon",
        BookInfo {
            abbrev: "Philem",
            single_chapter: true,
        },
    ),
    (
        "hebrews",
        BookInfo {
            abbrev: "Heb",
            single_chapter: false,
        },
    ),
    (
        "james",
        BookInfo {
            abbrev: "James",
            single_chapter: false,
        },
    ),
    (
        "1 peter",
        BookInfo {
            abbrev: "1 Pet",
            single_chapter: false,
        },
    ),
    (
        "2 peter",
        BookInfo {
            abbrev: "2 Pet",
            single_chapter: false,
        },
    ),
    (
        "1 john",
        BookInfo {
            abbrev: "1 John",
            single_chapter: false,
        },
    ),
    (
        "2 john",
        BookInfo {
            abbrev: "2 John",
            single_chapter: true,
        },
    ),
    (
        "3 john",
        BookInfo {
            abbrev: "3 John",
            single_chapter: true,
        },
    ),
    (
        "jude",
        BookInfo {
            abbrev: "Jude",
            single_chapter: true,
        },
    ),
    (
        "revelation",
        BookInfo {
            abbrev: "Rev",
            single_chapter: false,
        },
    ),
];

/// Look up a book by its full name (case-insensitive, trims whitespace).
pub fn lookup_book(name: &str) -> Option<BookInfo> {
    let key = name.trim().to_ascii_lowercase();
    BOOK_MAP
        .iter()
        .find(|(book_name, _)| *book_name == key)
        .map(|(_, info)| *info)
}

/// All single-chapter book names (lowercase keys from `BOOK_MAP`).
pub fn single_chapter_books() -> Vec<&'static str> {
    BOOK_MAP
        .iter()
        .filter(|(_, info)| info.single_chapter)
        .map(|(name, _)| *name)
        .collect()
}

use mcp_markdown_bible_enricher::books::{BOOK_MAP, BookInfo, lookup_book, single_chapter_books};

#[test]
fn finds_old_testament_books() {
    assert_eq!(
        lookup_book("Genesis"),
        Some(BookInfo {
            abbrev: "Gen",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Exodus"),
        Some(BookInfo {
            abbrev: "Exod",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Psalms"),
        Some(BookInfo {
            abbrev: "Ps",
            single_chapter: false
        })
    );
}

#[test]
fn finds_new_testament_books() {
    assert_eq!(
        lookup_book("Matthew"),
        Some(BookInfo {
            abbrev: "Matt",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Romans"),
        Some(BookInfo {
            abbrev: "Rom",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Revelation"),
        Some(BookInfo {
            abbrev: "Rev",
            single_chapter: false
        })
    );
}

#[test]
fn finds_numbered_books() {
    assert_eq!(
        lookup_book("1 Samuel"),
        Some(BookInfo {
            abbrev: "1 Sam",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("2 Kings"),
        Some(BookInfo {
            abbrev: "2 Kings",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("1 Corinthians"),
        Some(BookInfo {
            abbrev: "1 Cor",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("2 Peter"),
        Some(BookInfo {
            abbrev: "2 Pet",
            single_chapter: false
        })
    );
}

#[test]
fn identifies_single_chapter_books() {
    for (name, abbrev) in [
        ("Obadiah", "Obad"),
        ("Philemon", "Philem"),
        ("2 John", "2 John"),
        ("3 John", "3 John"),
        ("Jude", "Jude"),
    ] {
        assert_eq!(
            lookup_book(name),
            Some(BookInfo {
                abbrev,
                single_chapter: true
            })
        );
    }
}

#[test]
fn is_case_insensitive() {
    let expected = Some(BookInfo {
        abbrev: "Matt",
        single_chapter: false,
    });
    assert_eq!(lookup_book("MATTHEW"), expected);
    assert_eq!(lookup_book("matthew"), expected);
    assert_eq!(lookup_book("MaTtHeW"), expected);
}

#[test]
fn handles_whitespace() {
    assert_eq!(
        lookup_book("  Genesis  "),
        Some(BookInfo {
            abbrev: "Gen",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book(" 1 Samuel "),
        Some(BookInfo {
            abbrev: "1 Sam",
            single_chapter: false
        })
    );
}

#[test]
fn returns_none_for_unknown_books() {
    assert_eq!(lookup_book("Unknown Book"), None);
    assert_eq!(lookup_book("Maccabees"), None);
    assert_eq!(lookup_book(""), None);
}

#[test]
fn handles_alternative_book_names() {
    assert_eq!(
        lookup_book("Psalm"),
        Some(BookInfo {
            abbrev: "Ps",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Psalms"),
        Some(BookInfo {
            abbrev: "Ps",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Song of Solomon"),
        Some(BookInfo {
            abbrev: "Song",
            single_chapter: false
        })
    );
    assert_eq!(
        lookup_book("Song of Songs"),
        Some(BookInfo {
            abbrev: "Song",
            single_chapter: false
        })
    );
}

#[test]
fn finds_deuterocanonical_books() {
    for (name, abbrev) in [
        ("Tobit", "Tob"),
        ("Judith", "Jdt"),
        ("Wisdom", "Wis"),
        ("Sirach", "Sir"),
        ("Wisdom of Ben Sira", "Sir"),
        ("Ecclesiasticus", "Sir"),
        ("Baruch", "Bar"),
        ("1 Maccabees", "1 Macc"),
        ("2 Maccabees", "2 Macc"),
    ] {
        assert_eq!(
            lookup_book(name),
            Some(BookInfo {
                abbrev,
                single_chapter: false
            })
        );
    }
}

#[test]
fn book_map_contains_all_catholic_books_and_five_single_chapter_books() {
    assert!(BOOK_MAP.len() >= 73);
    assert_eq!(single_chapter_books().len(), 5);
    assert!(BOOK_MAP.iter().all(|(k, _)| *k == k.to_ascii_lowercase()));
}

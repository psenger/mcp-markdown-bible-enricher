use mcp_markdown_bible_enricher::{
    config::Config,
    enrichment::{enrich_markdown, enrich_markdown_with_config},
};

#[test]
fn simple_single_verse_reference() {
    let output = enrich_markdown("Read John 3:16 for hope.");
    assert!(output.contains(
        "[John 3:16](https://www.biblegateway.com/passage/?search=John%203%3A16&version=NRSVCE)"
    ));
    assert!(output.contains("[[John-03#v16]]"));
}

#[test]
fn verse_range() {
    let output = enrich_markdown("See Matthew 5:3-12.");
    assert!(output.contains("[Matthew 5:3-12]"));
    assert!(output.contains("[[Matt-05#v3]] - [[Matt-05#v12]]"));
}

#[test]
fn multiple_verses_in_same_chapter() {
    let output = enrich_markdown("Read 1 Samuel 16:1, 16:4-13 carefully.");
    assert!(output.contains("[1 Samuel 16:1, 16:4-13]"));
    assert!(output.contains("[[1 Sam-16#v1]]"));
    assert!(output.contains("[[1 Sam-16#v4]] - [[1 Sam-16#v13]]"));
}

#[test]
fn implicit_chapter_inheritance() {
    let output = enrich_markdown("See Psalm 23:1, 4, 6.");
    assert!(output.contains("[[Ps-23#v1]]"));
    assert!(output.contains("[[Ps-23#v4]]"));
    assert!(output.contains("[[Ps-23#v6]]"));
}

#[test]
fn old_testament_and_numbered_books() {
    let genesis = enrich_markdown("Genesis 1:1 says so.");
    assert!(genesis.contains("[Genesis 1:1]"));
    assert!(genesis.contains("[[Gen-01#v1]]"));

    let cor = enrich_markdown("Study 2 Corinthians 5:17.");
    assert!(cor.contains("[2 Corinthians 5:17]"));
    assert!(cor.contains("[[2 Cor-05#v17]]"));
}

#[test]
fn skips_already_linked_text() {
    let input = "See [John 3:16](https://example.com) already linked.";
    assert_eq!(enrich_markdown(input), input);
}

#[test]
fn enriches_backtick_wrapped_references() {
    let output = enrich_markdown("Reference `1 Samuel 16:1, 16:4-13:` in text.");
    assert!(output.contains("[1 Samuel 16:1, 16:4-13]"));
    assert!(!output.contains('`'));
}

#[test]
fn preserves_plain_text_and_handles_multiple_references() {
    let plain = "This is just plain text with no references.";
    assert_eq!(enrich_markdown(plain), plain);

    let multi = enrich_markdown("Genesis 1:1 and John 3:16 are important.");
    assert!(multi.contains("[Genesis 1:1]"));
    assert!(multi.contains("[John 3:16]"));
    assert!(multi.contains("[[Gen-01#v1]]"));
    assert!(multi.contains("[[John-03#v16]]"));
}

#[test]
fn ccc_reference_enrichment() {
    let single = enrich_markdown("Read CCC 528 about Jesus.");
    assert!(
        single.contains(
            "[CCC 528](https://www.catholiccrossreference.online/catechism/#!/search/528)"
        )
    );

    let range = enrich_markdown("See CCC 528-530.");
    assert!(range.contains("[CCC 528-530]"));
    assert!(range.contains("528-530"));

    let multi = enrich_markdown("Read CCC 528-530, 610-612 together.");
    assert!(multi.contains("[CCC 528-530, 610-612]"));

    let commas = enrich_markdown("Study CCC 100, 200, 300.");
    assert!(commas.contains("[CCC 100, 200, 300]"));

    let linked = "[CCC 528](https://example.com) already linked.";
    assert_eq!(enrich_markdown(linked), linked);
}

#[test]
fn combined_enrichment() {
    let output = enrich_markdown("Read CCC 528. Also see 1 Samuel 16:1, 16:4-13 and Matthew 2:6.");
    assert!(output.contains("[CCC 528]"));
    assert!(output.contains("[1 Samuel 16:1, 16:4-13]"));
    assert!(output.contains("[Matthew 2:6]"));
    assert!(output.contains("[[1 Sam-16#v1]]"));
    assert!(output.contains("[[Matt-02#v6]]"));
}

#[test]
fn respects_custom_config() {
    let config = Config {
        bible_version: "ESV".to_owned(),
        obsidian_format: "[[Bible/{abbrev}/{chapter}#v{verse}]]".to_owned(),
        include_obsidian_links: true,
        allowed_roots: Vec::new(),
    };
    let output = enrich_markdown_with_config("John 3:16", &config);
    assert!(output.contains("version=ESV"));
    assert!(output.contains("[[Bible/John/3#v16]]"));

    let no_obsidian = Config {
        bible_version: "NRSVCE".to_owned(),
        obsidian_format: "[[{abbrev}-{chapter2}#v{verse}]]".to_owned(),
        include_obsidian_links: false,
        allowed_roots: Vec::new(),
    };
    let output = enrich_markdown_with_config("John 3:16 and Jude 9 and Isaiah 53", &no_obsidian);
    assert!(output.contains("[John 3:16]"));
    assert!(output.contains("[Jude 9]"));
    assert!(output.contains("[Isaiah 53]"));
    assert!(!output.contains("[["));
}

#[test]
fn bare_chapter_references() {
    let isa = enrich_markdown("Isaiah 53");
    assert!(isa.contains(
        "[Isaiah 53](https://www.biblegateway.com/passage/?search=Isaiah%2053&version=NRSVCE)"
    ));
    assert!(isa.contains("[[Isa-53]]"));

    let ps = enrich_markdown("Psalm 91");
    assert!(ps.contains(
        "[Psalm 91](https://www.biblegateway.com/passage/?search=Psalm%2091&version=NRSVCE)"
    ));
    assert!(ps.contains("[[Ps-91]]"));

    assert!(enrich_markdown("John 3").contains("[[John-03]]"));
    assert!(enrich_markdown("1 Corinthians 13").contains("[[1 Cor-13]]"));

    let mixed = enrich_markdown("James 5:7; Isaiah 5:1-7; Psalm 91;");
    assert!(mixed.contains("[James 5:7]"));
    assert!(mixed.contains("[Isaiah 5:1-7]"));
    assert!(mixed.contains("[Psalm 91]"));

    let cv = enrich_markdown("John 3:16");
    assert!(cv.contains("[John 3:16]"));
    assert!(!cv.contains("[John 3]"));

    let once = enrich_markdown("Isaiah 53");
    assert_eq!(enrich_markdown(&once), once);

    let linked =
        "[Isaiah 53](https://www.biblegateway.com/passage/?search=Isaiah%2053&version=NRSVCE)";
    assert_eq!(enrich_markdown(linked), linked);
}

#[test]
fn single_chapter_bare_verse_references() {
    let jude = enrich_markdown("Jude 9");
    assert!(jude.contains(
        "[Jude 9](https://www.biblegateway.com/passage/?search=Jude%201%3A9&version=NRSVCE)"
    ));

    let range = enrich_markdown("Jude 9-14");
    assert!(range.contains(
        "[Jude 9-14](https://www.biblegateway.com/passage/?search=Jude%201%3A9-14&version=NRSVCE)"
    ));
    assert!(range.contains("[[Jude#v9]]"));
    assert!(range.contains("[[Jude#v14]]"));

    assert!(enrich_markdown("Obadiah 21").contains("Obadiah%201%3A21"));
    assert!(enrich_markdown("Philemon 25").contains("Philemon%201%3A25"));
    assert!(enrich_markdown("2 John 1").contains("2%20John%201%3A1"));
    assert!(enrich_markdown("3 John 14").contains("3%20John%201%3A14"));

    let once = enrich_markdown("Jude 9");
    assert_eq!(enrich_markdown(&once), once);

    let linked =
        "[Jude 9](https://www.biblegateway.com/passage/?search=Jude%201%3A9&version=NRSVCE)";
    assert_eq!(enrich_markdown(linked), linked);
}

#[test]
fn punctuation_termination_single_chapter() {
    for (input, expected) in [
        ("Jude 9.", "[Jude 9]"),
        ("Obadiah 21.", "[Obadiah 21]"),
        ("Philemon 25.", "[Philemon 25]"),
        ("2 John 1.", "[2 John 1]"),
        ("3 John 14.", "[3 John 14]"),
        ("Jude 9:", "[Jude 9]"),
        ("Jude 9...", "[Jude 9]"),
        ("See Jude 9.", "[Jude 9]"),
        ("- Jude 9.", "[Jude 9]"),
        ("> Jude 9.", "[Jude 9]"),
        ("\"See Jude 9.\"", "[Jude 9]"),
        ("'Jude 9.'", "[Jude 9]"),
        ("(cf. Jude 9.)", "[Jude 9]"),
    ] {
        assert!(
            enrich_markdown(input).contains(expected),
            "failed for {input}"
        );
    }

    let range_period = enrich_markdown("See Jude 9-14.");
    assert!(range_period.contains("[Jude 9-14]"));
    assert!(!range_period.contains(")-14."));
    assert_eq!(enrich_markdown(&range_period), range_period);
}

#[test]
fn punctuation_termination_deuterocanonical_and_bare_chapter() {
    for book in [
        "Tobit",
        "Judith",
        "Wisdom",
        "Sirach",
        "Baruch",
        "1 Maccabees",
        "2 Maccabees",
        "Ecclesiasticus",
        "Wisdom of Ben Sira",
        "Isaiah",
    ] {
        let num = if book == "Isaiah" { "53" } else { "1" };
        for suffix in [".", ":", "..."] {
            let input = format!("{book} {num}{suffix}");
            let expected = format!("[{book} {num}]");
            assert!(
                enrich_markdown(&input).contains(&expected),
                "failed for {input}"
            );
        }
    }

    assert!(enrich_markdown("Tobit 1:1").contains("[Tobit 1:1]"));
    assert!(enrich_markdown("Isaiah 53.1").contains("[Isaiah 53.1]"));

    let once = enrich_markdown("Isaiah 53.");
    assert_eq!(enrich_markdown(&once), once);
}

#[test]
fn frontmatter_protection() {
    let input = "---\ntags:\n  - John 3:16\n  - Jude 9\n  - Isaiah 53\nccc: CCC 528\n---\n\nRead John 3:16, Jude 9, Isaiah 53, and CCC 528.";
    let output = enrich_markdown(input);
    assert!(output.contains("  - John 3:16\n"));
    assert!(output.contains("  - Jude 9\n"));
    assert!(output.contains("  - Isaiah 53\n"));
    assert!(output.contains("ccc: CCC 528\n"));

    let body = output.split("---\n").nth(2).unwrap();
    assert!(body.contains("[John 3:16]"));
    assert!(body.contains("[Jude 9]"));
    assert!(body.contains("[Isaiah 53]"));
    assert!(body.contains("[CCC 528]"));
    assert_eq!(enrich_markdown(&output), output);

    // Closed with ...
    let dots = "---\ntags:\n  - John 3:16\n...\n\nRead John 3:16 today.";
    let dots_out = enrich_markdown(dots);
    assert!(dots_out.contains("  - John 3:16\n"));
    assert!(
        dots_out
            .split("...\n")
            .nth(1)
            .unwrap()
            .contains("[John 3:16]")
    );

    // Mid-document --- is NOT frontmatter
    let mid = "Some text.\n\n---\n\nJohn 3:16 is here.";
    let mid_out = enrich_markdown(mid);
    assert!(mid_out.contains("---"));
    assert!(mid_out.contains("[John 3:16]"));

    // Empty frontmatter
    let empty_fm = "---\n---\n\nRead John 3:16 today.";
    let empty_fm_out = enrich_markdown(empty_fm);
    assert!(empty_fm_out.starts_with("---\n---\n"));
    assert!(empty_fm_out.contains("[John 3:16]"));
}

#[test]
fn edge_cases_and_parenthetical_references() {
    assert_eq!(enrich_markdown(""), "");
    assert_eq!(
        enrich_markdown("Genesis and John without verses."),
        "Genesis and John without verses."
    );

    let unicode = enrich_markdown("Read John 3:16 — it's amazing!");
    assert!(unicode.contains("[John 3:16]"));
    assert!(unicode.contains('—'));

    for (input, expected) in [
        ("(Genesis 3:5)", "[[Gen-03#v5]]"),
        (
            "> *Ye shall be as gods* (Genesis 3:5)",
            "[Genesis 3:5](https://www.biblegateway.com/passage/?search=Genesis%203%3A5&version=NRSVCE)",
        ),
        ("(John 3:16)", "[[John-03#v16]]"),
        ("(Jude 9)", "[[Jude#v9]]"),
        ("(Obadiah 21)", "[Obadiah 21]"),
        ("(Isaiah 53)", "[[Isa-53]]"),
        ("(Psalm 91)", "[[Ps-91]]"),
    ] {
        let once = enrich_markdown(input);
        assert!(once.contains(expected), "failed for {input}");
        assert_eq!(enrich_markdown(&once), once, "not idempotent for {input}");
    }

    let linked_parens = "([Genesis 3:5](https://www.biblegateway.com/passage/?search=Genesis%203%3A5&version=NRSVCE) ( [[Gen-03#v5]] ))";
    assert_eq!(enrich_markdown(linked_parens), linked_parens);
}

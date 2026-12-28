# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rust MCP server that enriches Markdown documents with:
- **Bible Gateway links** (NRSVCE by default) for Bible references
- **Obsidian wiki-links** for cross-referencing in Obsidian vaults
- **Catholic Cross Reference links** for Catechism of the Catholic Church (CCC) references

Supports all 73 books of the Catholic Bible, including the 7 deuterocanonical books (Tobit, Judith, Wisdom, Sirach, Baruch, 1-2 Maccabees). Enrichment is **deterministic** — regex-based, no LLM inference involved in the transformation.

## Development Commands

Keep the server, build, Docker image, and test tooling free of JavaScript, TypeScript, and Node.js.

```bash
cargo build --locked
cargo build --locked --release
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
docker compose build
```

Run a single test file:
```bash
cargo test --locked --test enrichment
```

Run a single test by name:
```bash
cargo test --locked --test enrichment bare_chapter_references
```

## Architecture

### Entry point: `src/main.rs`

Selects the transport:
- Default (no args): **stdio**
- `--http`: **Streamable HTTP** serving `/mcp` on `MCP_BIND_ADDRESS` (default `127.0.0.1`) and `PORT` (default `3000`)
- `--help` / `-h` and `--version` / `-V`

### MCP server: `src/server.rs`

Registers:
- **Tools**: `bible_enrich_markdown` (string → string), `bible_enrich_file` (file path → file)
- **Prompts**: `bible_enrich_document` (instructs client to call the tool), `help` (inline docs)

Uses `rmcp` 3.13 with stdio and Streamable HTTP (`axum`) transports.

### Core logic: `src/enrichment.rs`

`enrich_markdown()` (using env config loaded once at first use) and `enrich_markdown_with_config()` (explicit `Config`) strip YAML frontmatter first (reattaching it unchanged at the end), then apply **five sequential regex passes** to the body using `fancy-regex`:

| Pass | Regex | Handles |
|---|---|---|
| 1 | `BACKTICK_BIBLE_RE` | Backtick-wrapped refs like `` `1 Samuel 16:1:` `` — unwraps then enriches |
| 2 | `BIBLE_REF_RE` | Plain-text `chapter:verse` refs not already inside a Markdown link |
| 2b | `SINGLE_CHAPTER_REF_RE` | Bare-verse refs for single-chapter books: `Jude 9`, `Obadiah 21` |
| 2c | `BARE_CHAPTER_REF_RE` | Chapter-only refs: `Isaiah 53`, `Psalm 91` |
| 3 | `CCC_RE` | Catechism refs: `CCC 528`, `CCC 528-530, 610-612` |

**Pass ordering is fixed and load-bearing.** Passes 2b and 2c run after pass 2 so that already-enriched text is protected by the negative lookbehind; pass 2c runs after 2b so single-chapter books aren't double-processed. See `agent-os/standards/enrichment/three-pass-ordering` for the rationale.

### Book mapping: `src/books.rs`

- `BOOK_MAP`: `&[(&str, BookInfo)]` keyed by **lowercase** book name. Values: `{ abbrev, single_chapter }`.
- `single_chapter_books()`: derived helper used to build `SINGLE_CHAPTER_REF_RE`.
- `lookup_book()`: case-insensitive lookup that trims whitespace and lowercases input.

### Configuration: `src/config.rs`

`load_config()` reads env vars once at first access (`LazyLock<Config>` in `enrichment.rs`). Tests pass explicit `Config` values to `enrich_markdown_with_config()`.

| Variable | Default | Notes |
|---|---|---|
| `BIBLE_VERSION` | `NRSVCE` | Translation used in Bible Gateway URLs |
| `OBSIDIAN_FORMAT` | `[[{abbrev}-{chapter2}#v{verse}]]` | Placeholders: `{abbrev}`, `{chapter}`, `{chapter2}`, `{verse}` |
| `INCLUDE_OBSIDIAN_LINKS` | `true` | Only `"false"` disables; any other value enables |
| `BIBLE_ALLOWED_ROOTS` | *(unset)* | Optional path-separated allowlist for `bible_enrich_file`; fails closed if any entry cannot be canonicalized |

## Testing Conventions

- `tests/books.rs` — book lookup, aliases, deuterocanonical, single-chapter books
- `tests/config.rs` — defaults and `format_obsidian_link` templates
- `tests/enrichment.rs` — all 5 regex passes, idempotency, frontmatter, punctuation, custom config
- `tests/transports.rs` — stdio subprocess, Streamable HTTP session lifecycle, prompts, CLI flags, SIGTERM shutdown

## Commit Message Format

This project uses [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```
<type>[optional scope]: <description>
```

Never add `Co-Authored-By` trailers.

## Pull Request Format

PRs must use `.github/PULL_REQUEST_TEMPLATE.md` and close an issue (`Closes #N`).

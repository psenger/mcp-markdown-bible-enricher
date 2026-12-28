---
name: Bug report
about: Something is not being enriched correctly, or the server is behaving unexpectedly
title: "fix: "
labels: bug
assignees: ""
---

## What happened

<!-- Describe the problem clearly. -->

## Input

<!-- Paste the exact Markdown text that produced the wrong output. -->

```markdown

```

## Expected output

<!-- What should the enriched text look like? -->

```markdown

```

## Actual output

<!-- What did you actually get? -->

```markdown

```

## Environment

- Server version: <!-- e.g. 0.3.1 — run mcp-markdown-bible-enricher --version or check Cargo.toml -->
- MCP client: <!-- Claude Desktop / Claude Code / Cursor / other -->
- `BIBLE_VERSION` env var: <!-- e.g. NRSVCE, or "default" if not set -->
- `OBSIDIAN_FORMAT` env var: <!-- e.g. default, or your custom format -->
- `INCLUDE_OBSIDIAN_LINKS` env var: <!-- true / false / default -->
- Rust / Docker version: <!-- rustc --version or docker --version -->
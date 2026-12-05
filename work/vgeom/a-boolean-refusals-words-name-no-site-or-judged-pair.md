---
id: a-boolean-refusals-words-name-no-site-or-judged-pair
kind: issue
title: a boolean refusal's words name neither its site nor the judged pair
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by `vgeom/node-failure-site`. A boolean's refusal now carries its
site and, for a combine's judgement or box read, which members it was
(`NodeErrorKind::Boolean { site }`, `Site::at`,
`crates/editor-core/src/eval/site.rs`). Neither reaches the words: the
arm's `Display` (`eval/mod.rs`, "the Boolean op refused: …") is
unchanged. A blend's `Display` still names its edge from the site, as it
did from its `edge` field.

Saying the site or the pair in the sentence changes the text the API
reports a node failure in (the Python exception carries it), which that
unit held back as a fork. Decide whether the words should name the pair,
as `FoldStep`'s already names its member, and the cited entities.

The Python binding of the site types is separate, ordinary work:
`work/vgeom/python-binds-no-node-failure-site.md`.

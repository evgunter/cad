---
id: a-boolean-refusals-words-name-no-site-or-judged-pair
kind: issue
title: a boolean refusal's words and the Python surface carry neither its site nor the judged pair
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by `vgeom/node-failure-site`. A boolean's refusal now carries its
site and, for a combine's judgement or box read, which members it was
(`NodeErrorKind::Boolean { site }`, `Site::at`,
`crates/editor-core/src/eval/site.rs`). Neither reaches words: the
arm's `Display` (`eval/mod.rs`, "the Boolean op refused: …") is
unchanged, and the Python surface (`crates/pncad-py`) exposes neither
`site()` nor the judged pair. A blend's `Display` still names its edge
from the site, as it did from its `edge` field.

Saying the site or the pair in the sentence, or binding `site()` in
Python, changes how the API reports node errors publicly, which that
unit held back as a fork. Decide whether the words should name the pair
(as `FoldStep`'s already names its member) and the cited entities, and
whether Python binds the site for a consumer that marks it.

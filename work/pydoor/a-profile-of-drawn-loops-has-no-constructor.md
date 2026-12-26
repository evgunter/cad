---
id: a-profile-of-drawn-loops-has-no-constructor
kind: issue
title: ProfileProgram has no constructor from drawn loops, so about 610 literals write empty ids, no face and an into per loop
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by the review of PR 11564. A caller that only draws loops writes the
whole payload out: `ProfileProgram { loops: vec![outline.into(), hole.into()],
ids: Vec::new(), on: None }` (`crates/editor-core/src/program.rs`,
`ProfileProgram`). `ids: Vec::new()` stands about 610 times in the tree's
Rust and Markdown, nearly all of them tests. The ids are always empty there,
since the insert door mints them, and each `.into()` says only that a loop is
drawn once.

`rust-document-authoring-has-no-profile-frame-or-insert-sugar` wants a node
from a closed path in one call. This is the payload under it, from
`LoopProgram`s.

Done when `ProfileProgram` has one constructor that takes drawn loops (any
iterator of what converts into a `LoopEntry`), and the literals that draw
only loops use it.

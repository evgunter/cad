---
id: an-expression-refusal-spells-its-variables-as-text
kind: issue
title: kernel: Evaluation::reading_spoken flattens an expression's refusal to text, though EvalError has a Say
status: open
opened: 2026-11-23
priority: P3
cost: C
refs: [some-spoken-causes-and-reports-are-still-text, viewer-pane-lines-spell-their-nodes-as-text]
---

Found by the review of `some-spoken-causes-and-reports-are-still-text` (PR #7576).

`expr::EvalError` now has a `Say` that mentions each variable (`crates/editor-core/src/expr.rs`), and `ObservedRefusal`'s own `Say` says it as a piece (`crates/editor-core/src/eval/measure.rs`). One reader still takes its text: `Evaluation::reading_spoken` (`crates/editor-core/src/eval/mod.rs`), on `ObservedRefusal::Expr`, writes `Sentence::from(source.to_string())`. So a cause read off a value that no measure is under says its variables as words, by id.

**The fix.** Say `source` as a piece there too, through the speaker.

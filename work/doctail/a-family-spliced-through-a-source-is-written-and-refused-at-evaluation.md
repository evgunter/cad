---
id: a-family-spliced-through-a-source-is-written-and-refused-at-evaluation
kind: issue
title: A union or assemble that splices a family through a source is admitted by the edit door and refuses at evaluation
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the unit `doors/lists-keep-their-entries` (DOORS).

`P` is a pattern in the world. `Assemble { members: […source(P)] }`, and `Assemble` over `source(P)` read as a family (`Bodies::Family`), both insert, and evaluate to `NodeErrorKind::WrongOperand { expected: "body", found: "family" }`. The same two over `P` itself evaluate.

The edit door admits it on purpose: `Doc::spell` splices what is a family *through its sources* (`crates/editor-core/src/repetition.rs`). So either the evaluation reads a family through a source, or the door refuses it.

**Closes when** the two agree, with a row for each of the two spellings.

Met again by a REFS designer's run (2026-12-26), with a member left out:
`assemble([…u less u[1]])`, `u` a source that reads a family, refuses
`WrongOperand`, and a `union` of the same list builds.

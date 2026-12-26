---
id: a-binder-cannot-range-over-a-familys-keys
kind: issue
title: A binder cannot range over a family's keys, so a pattern of a pattern names the count instead
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`docs/DESIGN.md` `[repetition]`: a binder's domain is a range `0..N`, or a family's own keys (`k in holes`). The code has the range alone: `editor_core::Index` (`crates/editor-core/src/var.rs`) holds a `count` and a seat.

**What it costs today.** A pattern of a pattern (`DocSession::add_pattern`, `crates/viewer/src/session.rs`) is a binder over the row's keys, `{i in P, k in 0..M: place(P[i])}`. It is written `{i in 0..copies, …}`, and the press gives the row's own count the name `copies`, so that both read one count (`KeyBinder`, `crates/viewer/src/combine.rs`). So the person gets a variable that they did not ask for. A number typed later at the row's own count parts the two: with more members the grid is short, with nothing said, and with fewer it refuses, naming the member it misses.

**The grid's own copy of the count parts in silence too** (the review of PR 10938). The grid's binder has a count of its own for the row's keys, `k1 = copies`, and the panel draws a field for it. A smaller number typed there leaves the grid short of the row, and nothing says so. A larger one refuses. An index that ranges over the row's keys has no such field.

**Closes when** an index can range over a family's keys, in the document and the file, `KeyBinder` writes that and names nothing, and the *Not yet* beside the clause goes.

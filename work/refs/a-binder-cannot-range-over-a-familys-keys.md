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

**What it costs today.** A pattern of a pattern (`DocSession::add_pattern`, `crates/viewer/src/session.rs`) is a binder over the row's keys, `{i in P, k in 0..M: place(P[i])}`. It is written `{i in 0..copies, …}`, and the press gives the row's own count the name `copies`, so that the count is stated once (`KeysOf`, `crates/viewer/src/combine.rs`). So the person gets a variable that they did not ask for. A number typed later at the row's own count parts the two: with more members the grid is short, with nothing said, and with fewer it refuses, naming the member it misses.

**Closes when** an index can range over a family's keys, in the document and the file, `KeysOf` writes that and names nothing, and the *Not yet* beside the clause goes.

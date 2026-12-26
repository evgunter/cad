---
id: the-end-faces-two-conic-reading-takes-each-ones-centre
kind: issue
title: the blend end face's two-conic clearance (rounds_apart) reads each conic's centre and discs, owed one's level along the other's position
status: open
opened: 2026-12-13
priority: P3
cost: C
refs: [9165]
---


Filed by `conic/poly-sweep` (PR 9165).

`crates/sweep/src/blend/open/end_face.rs` `rounds_apart` is the two-conic arm of `apart`, the end face's clearance between a cycle piece and a rim piece. It reads each conic's centre through the gated `Conic::frame` and bounds the other piece's distance from it by the conic's major and minor discs. It holds the end face's one remaining `#[expect(clippy::disallowed_methods)]` that names a comparison of two conics. `two-conics-are-compared-through-three-doors` does not list it among its readers.

**Close:** read the two pieces through that row's "one's level along the other's position" door, which has landed (`two-conics-are-compared-through-three-doors`, closed), and drop the `#[expect]` and its pin in `scripts/gates/conic-centre-reads.counts`.

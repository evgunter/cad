---
id: a-derived-edge-drops-its-sketch-record-without-a-word
kind: issue
title: An offset or a draft that derives an edge's section drops the edge's sketch record without a word
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by the review of PR 10954, by reading. No body is known to reach it.

An edge whose two surfaces under-determine it (`EdgeDescription::OnPair`) may
keep a sketch record beside the pair. Two doors re-ask the pair with no record
to hand on (`|| Ok(None)`), so where the moved pair still under-determines the
edge, its record is gone and nothing says so:

- `derive_edge` (`crates/topo/src/replace_face.rs`), whose arm for a section
  that is a wall's own iso also states `declared: None`;
- the draft door's restated edges (`crates/topo/src/draft.rs`).

`derive_edge`'s doc says why: a derived edge is not the curve that a sketch
drew. `docs/PCURVE-UNIFY-DESIGN.md` (U2, Q3) has an offset carry the record. What
would close it: a body that reaches either arm, and then either the record drawn
again by `offset_restate::reauthor` or a refusal that says it cannot follow.

---
id: a-link-that-tries-its-reference-points-in-turn-leaves-the-ones-that-did-not-answer
kind: issue
title: A link reads a point's side from its reference points in turn and keeps the ones that did not answer on the record, so a leaf parts
status: open
opened: 2026-12-24
priority: P1
---

What two reviews of PR 10503 found parting most often once the pair walk was
cured, in documents drawn on a lattice. On that PR's final tree it is what
parted in each of the 3 of 131 drawn documents that did.

**The pose** (ε 1e-9, read door open, 6 leaves): `editor-core`'s
`review_10503_members`, `REVIEW_PARTED=1 REVIEW_SEED=3 REVIEW_FROM=17
REVIEW_DRAWS=1`. The triangle `(0,2), (1,2), (1,3)`, one thick from `z = 1`,
less the rectangle `[0, 0.5 + t] × [2, 3]`, one thick from `z = 0.5`, `t` in
`±0.11`. The leaf `t` in `[-0.11, -0.055]` parts at the subtract, choice step
4336. `REVIEW_SEED=2 REVIEW_FROM=16` (a union) and `REVIEW_SEED=4
REVIEW_FROM=18` (an intersect) part alike.

**Where**: after two `topo::LinkRead::Plane` Negative, the witness reads
`LinkRead::Wedge` Negative six times and the leaf goes on to
`LinkRead::Arc` Positive.

**By reading, not run**: `crates/topo/src/link.rs` climbs a link's reference
points with `climb(Answering::First, references, ..)`, each first cleared by its
arc (`Arc`), then read against every wedge (`Wedge`). A reference that passes
leaves its readings and the climb goes on. Over a box, which reference answers
first can be another than at the nominal, though the side is the same. That is
this program's class: one question, its attempts tried in turn, for
`k_stats::read_in_turn`.

**Done** when the three poses certify or stop undecided.

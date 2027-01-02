---
id: which-side-of-a-division-a-ring-is-on-is-one-question-under-three-names
kind: issue
title: Which side of a division a ring is on is one recorded question under three names and two answer types
status: open
opened: 2027-01-02
priority: P3
cost: E
---

**Found** by the review of PR 12000.

The record holds the side of a ring that a cut leaves a bystander under three names:

- `ChordJoinRead::RingSide` (`crates/topo/src/chord_join.rs`) and `FateRead::RingSide` (`crates/topo/src/boolean/fate.rs`),
  both read through `crates/topo/src/loop_side.rs` and answered as a `DivisionSide`. They differ in their enum alone.
- `RingPathRead::RingSide` (`path_ring_side`, `chord_join.rs`), on a curved face, answered as that module's own
  `RingSide`, which has a tie besides.

Each has its words by hand in `QUESTIONS` (`crates/topo/src/boolean/mod.rs`), and a fourth would start with none.
Whether the curved face needs its own reader at all is
`work/selftouch/a-ring-on-a-round-face-has-two-readers-and-needs-one.md`'s.

**Beside it, one shape of the reader door.** `path_ring_side` asks by `k_stats::ask_in_turn` with a list of one attempt,
`[()]`, since `ask`'s ending cannot be `Aborts` (`crates/geom-core/src/k_stats.rs`). So its refusal is a pair, whose
second half is there for the closure to hand back. An `ask` whose ending may be `Aborts` would do without both. Its other
callers were not looked at for the same shape.

**Done when** the three are one question with one answer type, or a reason for each to stand apart is written at
`loop_side.rs`; and `path_ring_side` asks without the list of one.

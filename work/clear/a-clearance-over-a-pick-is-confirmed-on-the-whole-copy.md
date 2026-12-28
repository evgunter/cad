---
id: a-clearance-over-a-pick-is-confirmed-on-the-whole-copy
kind: issue
title: A clearance over a picked piece is confirmed on the whole copy's body, and two picks of one copy are taken for one body
status: open
opened: 2026-12-26
priority: P1
cost: M
---


A clearance claim's seat may read a pick, one piece of a placed copy.
`wire_clearance` (`crates/editor-core/src/eval/wire.rs`) reads the right
piece for the interval sweep, but addresses it as `(at, 0)`, the copy's
node and its body 0, with no pick path. Two readers of that address then
take the wrong body:

- **`Witnessing::bodies`**, the `f64` rebuild that confirms a pair,
  answers the whole copy's body. The pair's faces are keys into the
  piece's body, so they name other faces there.
- **`ClearanceSeat::same_body`** (`crates/editor-core/src/measure.rs`)
  compares the address alone, so two picks of one copy are one body: the
  sweep is a self-clearance, and the seats' material is not asked.

**Seen at `Interval`** (2026-12-26), on `two_bolts` in
`crates/editor-core/tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs`:
one copy holds a bolt 1 tall twice, `p1` at 0 and `p2` at 2 along z.

- `clearance(p2, lid) ≥ 3`, the lid's underside at 5: the truth is 2, so
  violated. It refuses `witness_unverified`, "the f64 rebuild measures
  4.5", which is the lid's top (5.5) from the **lower** bolt's top (1).
  A selection of `p2`'s top refuses alike. `p1` in its place answers
  rightly.
- `clearance(p1, p2) ≥ 0.5`, 1 apart: panics in a debug build at
  `Sweep::run` (`crates/topo/src/clearance.rs`), "two sides of one body
  are read through no motion".

**Not verified**: what a release build answers for two picks of one copy,
and whether a pair on the wrong body can confirm a false verdict.

**Wanted.** The seat's address carries the pick's path, the rebuild reads
the piece it reaches as the lane does (`pick_of`), and two seats are one
body only where the paths agree too. The report's sides then have the
piece to name as well.

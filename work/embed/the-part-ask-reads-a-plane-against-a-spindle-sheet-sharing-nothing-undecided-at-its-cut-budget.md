---
id: the-part-ask-reads-a-plane-against-a-spindle-sheet-sharing-nothing-undecided-at-its-cut-budget
kind: issue
title: Asked of a plane and a spindle sheet that share nothing, the part reading spends its 4096 cuts undecided where the cell walk holds
status: open
opened: 2026-12-20
priority: P4
cost: M
---


## Finding

From `embed/share-nothing-parts`'s first measurement (2026-12-20; main
`faae27bf1b`; gate `test` env, `f64`, ε = 1e-9). A probe asked
`part_distance::ask` (`crates/topo/src/clearance/part_distance.rs`)
of every share-nothing candidate pair of the embedding sweep
(`Bound`'s candidate loop in `crates/topo/src/clearance.rs`). On main
nothing asks it of such a pair, so this is latent: it surfaces the day
a pair that shares nothing is asked its parts.

- **The pair.** `bool3_torus_doors::a_spindle_copy_crossing_beside_the_rim_reads_its_crossing`
  (`crates/sweep/tests/bool3_torus_doors.rs`): the plane `2v1` against
  the spindle sheet `5v5`, which share nothing.
- **The reading.** `Budget { stop: RunCuts { max_run_cuts: 4096 }, a: 2v1, b: 5v5 }`,
  828 ms per ask, both times it was asked.
- **The walk.** The same pair, asked alone through the door's sweep,
  holds.

So the part reading, asked before the walk with its refusal held, as
the near-run asks are, would turn a pair the walk holds into a budget
refusal. Which part spends the cuts was not traced; it may be
`the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing`,
since fixed (`read_to_face` answers `Read::AtBand` for a stalled bracket
whose low end is in the band), so measure this pair again first.

**Band (2026-12-20).** P4: a latent refusal, not latent unsoundness.
Nothing asks the part reading of a pair that shares nothing today, and
where it would, it refuses rather than passes.

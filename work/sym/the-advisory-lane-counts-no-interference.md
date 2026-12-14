---
id: the-advisory-lane-counts-no-interference
kind: issue
title: The advisory lane counts no interference: monte_carlo's report carries assertions and measures but not the ⊔ census, so a study replays its draws to count overlaps
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

From `work/sym/the-chain-demo-detects-no-self-intersection.md`.

`editor_core::mc::monte_carlo` (`crates/editor-core/src/mc.rs`) reduces
each draw's evaluation to measure values and assertion verdicts
(`McReport::measures`, `McReport::assertions`). The `⊔` census — the
ratified door for two parts sharing material (DESIGN.md
`[operations.operators]`) — is not among them: `run_checks` is never
called on a draw. So a study that asks "in how many draws do these
parts interfere" replays the draws itself
(`sample_offsets` + a value edit + `evaluate` + `run_checks`), which
is what `demos/tour/src/mcchain.rs` does (`replay`, `interference`).

The clearance assertion does not stand in for it: at `f64` it refuses
`ClearanceRefusal::NeedsCertifyingLane` by design (512/512 undecided on
the chain), and on a certifying lane it reads the distance between
two point sets, which is zero for parts that touch and for parts that
overlap alike.

Measured cost of the replayed census on the chain (four links, 512
draws, release at opt-level 1): about 0.35 s a draw with the default
registry.

## What a fix needs

An `McReport` row per `⊔`, counting the draws whose census reported an
interference between each pair of copies (and the draws it could not
look at), so the advisory lane says it the way it says an assertion's
violation fraction.

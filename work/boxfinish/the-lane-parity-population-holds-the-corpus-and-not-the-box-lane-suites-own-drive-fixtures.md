---
id: the-lane-parity-population-holds-the-corpus-and-not-the-box-lane-suites-own-drive-fixtures
kind: issue
title: The lane-parity test's witnesses are the corpus and the tour's, not the fixtures the box-lane suites drive
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Left by the parted gate (PR 8455, 2026-12-06). E6's rule that a
drive's witness and its zero-width replay record alike is held by
`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`
over the corpus (every node kind a document evaluates, checked) and by
`demos/tour/tests/lanes_at_the_nominal.rs` over the tour's drives. The
documents the box-lane suites themselves drive are local functions in
31 suite files (`notch`, `riser`, `slab`, the plates, the stackup and
clearance fixtures, ...), so no test reaches them as a population.

**Measured on main `81dc0f23b` (2026-12-05), by an instrument in
`drive()` that replayed each drive's witness on the zero-width box at
the drive's lane (never committed):** the 82 drive-calling modules of
`editor-core`'s suite ran 290 drives over 50 distinct witnesses; 49
record alike. One differs: `e6_drive_over_a_loft_at_interval`'s loft,
whose `Skin` builds at `f64` and fails at the box scalar with no
escalation (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
The range searches' 10 witnesses record alike.

What closing this takes: the suites' drive fixtures reachable as one
list (a shared module the suites build from, as `tests/corpus` is),
and the parity test run over it with the loft listed beside its row.
(BOXFINISH parted-gate lane)

## Band (2026-12-24, tracker clean-up)

Moved from P2 to P3. This is a test that would miss a silent bug and not a known defect, and `work/README.md` puts tooling that prevents silent bugs at P3.

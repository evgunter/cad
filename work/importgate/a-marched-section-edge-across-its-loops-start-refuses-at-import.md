---
id: a-marched-section-edge-across-its-loops-start-refuses-at-import
kind: issue
title: step-import: TAIL_TURBINE's cylinder × sphere section edges refuse once its two cylinder records are one (a built spline carrier whose end reads at or before its start)
status: closed
opened: 2026-11-19
priority: P2
cost: M
closed: 2026-12-23
pr: 10265
branch: importgate/curved-rings
---


Found by `importgate/snap`, whose round one-record
(`crates/step-import/src/one_record.rs`, `one_round_record`) joins
`TAIL_TURBINE`'s two records of one cylinder (`#152`, `#563`), so its
import gets past the two-records refusal.

## What

`tests/fixtures/wild/stepcode/TAIL_TURBINE.stp` then refuses on the two
edges its cylinder `#152` and its sphere `#506` (off the cylinder's axis)
share, `#170` and `#217`, whose printed carriers are quintic splines:

- at ε 1e-9 and 1e-12, `#217`: "a built spline carrier whose end reads
  at or before its start (an edge across a marched loop's start)",
  not-yet-supported naming this row (`crates/step-import/src/build.rs`,
  `params`, `MARCHED_LANE`). The marched section's loop is built whole
  (`served_pair`, `whole_loop`), a closed spline on `[0, 1]`, and the
  edge's built ends are read on it by `spline_end_param`: measured,
  `#217`'s ends both read at parameter 1, the loop's start, where its
  sibling `#170` runs from 0.027 to 0.766, so `#217` is the rest of the
  loop, across its start, which has no increasing interval on the
  clamped whole loop. That its ends read at all is not measured further.
- at ε 1e-6, `#170`: "no intensional description certifies …
  geometry attachment gate".

`tests/tier_gate.rs` pins each in its own cell (`TAIL_TURBINE_SECTION_ENDS`
at 1e-9 and 1e-12, `TAIL_TURBINE_SECTION_UNCERTIFIED` at 1e-6), and
`tests/wild.rs` reads those cells.

## What would close it

An edge on a periodic marched loop read as the arc between its built
ends whichever way the loop's start falls, and `TAIL_TURBINE` importing
(or refusing on its next frontier).

## Closed

A marched loop is turned to run with the printed edge and then opened at the
middle of the part the edge leaves out (`build.rs`, `opened`), so the edge's
ends read in order on it wherever the loop's own start falls. A foot on a
loop is `geom::PeriodicNurbs3::project`'s, in the carrier's own parameter
whichever way the loop runs, and past the loop's start where the foot is
there. `a_split_marched_loop_reads_back_in_either_sense` holds it on bodies
the kernel builds.
`TAIL_TURBINE.stp` imports at ε 1e-9, 1e-6 and 1e-12, at 82452.623 mm³
against Open CASCADE's 82452.381; its edges are printed to 5 µm and the
import builds them where their surfaces meet, which is that difference.

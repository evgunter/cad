---
id: real-margin-dependency-widening
kind: issue
title: Real margins whose enclosure widens because their terms share a parameter: what the read door leaves is unmeasured
status: open
opened: 2026-09-04
priority: P2
cost: M
---

ERROR-DESIGN E12 names three things that can bound a certified box. This is
the second: a real margin whose enclosure widens because its terms share a
parameter.

Most of what the row was opened for is answered. Ev decided on PR 7852 that
over a box a value is its expression, and the read door
(`crates/geom-core/src/sym/read.rs`, PR 8459) encloses a margin from its
expression, first order first, where the value is undecided. The slab's
ceiling no longer depends on ε
(`m10_3_driver_interval::the_certification_width_is_no_longer_bounded_by_epsilon`)
and the plate's is its real flip
(`m10_10_pins_interval::m10_10_the_plates_ceiling_is_the_flip`).

## What is owed

Measure what the read door leaves on the other sites that this row
recorded before it existed:

- `profile::Gate::ArcDiameterClearance` on the two-hole bracket at ±0.5 mm:
  an enclosure of `[-3e-4, 1.7e-3]` on a margin worth 0.73 mm;
- the D-tab with a literal bulge (`m10_10_evidence_interval`'s
  `r2_d_tab_literal` rows): bounded at 0.43 to 0.56 of its study by the
  wedge and by the arc's diameter clearance;
- a Newell plane whose normal's enclosure reaches zero over a wide box,
  which reads as an invalid margin, so that bisection cannot narrow it.

Where one still widens, name why the door does not narrow it. If none
does, close this and correct E12's line.

**2026-12-24 (tracker clean-up):** Cut to what remains, with corrected names; the original tables are in this file's history.

## Read 2026-12-26 (nothing run)

- `profile::Gate::ArcDiameterClearance`: where `seg.rs` builds the arc, the margin is now spelled `2r·cos²(|Δθ|/4) / (1 + sin(|Δθ|/4))`, not `2r − |a − apex|`. An even power is tight across zero at `Interval` (`powi_is_tight_across_zero`), so with `r` and the denominator positive the enclosure's lower end is likely never below zero. The recorded `[-3e-4, 1.7e-3]` is then likely from an older spelling; its width still needs the run.
- In the current form the span appears twice and the radius once, so what sharing is left is between `cos²` and `1 + sin`, and between `r` and the span.
- The Newell normal is still squared with no decision (`geom-brep`'s `newell.rs`, whose own allowance names `work/onehome/newell-plane-squares-its-normal-and-reference-undecided.md`). So the third bullet likely waits on that row's decided mint.

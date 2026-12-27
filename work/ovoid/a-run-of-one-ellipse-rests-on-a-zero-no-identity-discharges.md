---
id: a-run-of-one-ellipse-rests-on-a-zero-no-identity-discharges
kind: issue
title: A run of two arcs of one ellipse rests on a Zero that no identity discharges, since the ellipses' gap carries its rounding
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found while the revolve learned an ellipse (`ovoid/revolve-spheroid`).

Two consecutive arcs of one ellipse sweep one wall, and the run's carrier rests on the Zero that made it one (`sweep::swept::cosurface`, `[coincidence.structural]`). For two arcs of a circle that margin is the centres' distance plus the radii's difference, so a circle cut in two reads an identity and a proof through its wall discharges it. For two arcs of an ellipse it is `SketchSpan::carriers_gap` (`crates/geom-brep/src/curve_pair/plane.rs`), which adds the reading's rounding charge (`one_curve_gap`, `crates/geom-brep/src/curve_pair/pose.rs`). A charge is no zero form, so the Zero stays open however the two ellipses are written, and a proof that reads the wall answers for a coincidence that holds by construction.

It errs toward refusing: nothing is proved that should not be. The revolve's row `a_spheroid_rests_on_the_zeros_it_was_read_on` (`crates/sweep/src/revolve/spheroid_rows.rs`) holds the run open with a pointer here.

`one_curve` in the same file has the way through: it asks the bare gap first and takes a proven zero, and charges only a gap that is not one. The span's reading would answer the same way, and `cosurface` rest on the bare gap where it is proven.

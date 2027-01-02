---
id: pinch-corner-wedge-levers-a-pair-by-one-side
kind: issue
title: Tier 3's pinch corner weighs the angle between two sides by the second one's length alone
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`validate::wedge_holds_tied` reads each sign between two sides `x` and `y` by
`y.decide(x, …)`, and `WedgeSide::decide` (`crates/topo/src/validate.rs`)
levers it at `y`'s length (`geom_brep::SideLength::decide_levered`). Two sides
part by the angle between them times how far both run, so the lever is the
shorter of the two, as `star::corner::corner_holds` takes it
(`geom_brep::sector_shape::CornerArm::of`). With a short side beside a long one,
the same corner is read by the short run or the long one by which of its bounds
is asked: decided over the long one, where the two are within ε as far as both
run.

Read from the code, not yet from a run. The census's line wedges had the same
fault and no longer read through this function
(`census::wedge_run_rows::a_lean_is_weighed_over_the_narrower_faces_run`).

Its callers besides the pinch corner are `tied_vertex.rs`
(`CornerFace::side_of`) and `cuts.rs` (`corner_holding`), so a cure moves all
three. A side placed at another point carries its gap, which the lesser of two
lengths has to keep.

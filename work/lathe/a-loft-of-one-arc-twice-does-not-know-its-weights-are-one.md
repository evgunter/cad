---
id: a-loft-of-one-arc-twice-does-not-know-its-weights-are-one
kind: issue
title: A loft between two sections that draw one arc does not know at Interval that their weights are one, so its cap does not move
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review of PR 11808, finding 3.

An arc's weight is `cos(Δ/2)`, an interval at `Interval` from rounding alone. A loft computes it for each section from that section's own arc. Two sections that draw the same arc then hold equal brackets, and two equal brackets may be two weights, so `sweep::skin` (`skin_with`, `crates/sweep/src/skin.rs`) does not say of the wall that its weights are one column. No loft along a curve says so either, though its sections are copies of one: the fitted sweep did, and is gone.

**What it costs.** The top cap of a prism lofted between two such sections, moved in by 0.05, builds at `f64` and refuses `NurbsLaneUnsupported` at `Interval`: `translates_along` (`crates/topo/src/offset_derive.rs`) needs the weights constant along the move. The volume takes the lane for weights that vary both ways, which is right and slower. `a_lofted_arc_prisms_cap_does_not_move_at_interval_yet` (`crates/sweep/tests/a_lofted_arcs_walls_do_not_say_their_weights_are_one_yet.rs`) pins the refusal.

**What is missing.** The datum that the two arcs share is their bulge, and it is gone by then: an arc is held as `Arc2 { centre, radius, sweep }` (`crates/geom-core/src/arc.rs`), and `sweep = 4·atan(bulge)` is already an interval. An arc that kept the number its sweep was made from would let the skin say that two weights are one function of one number. Comparing the sweeps' brackets would be wrong: over a box, two sections' bulges are two variables with one bracket.

At `Sym<Interval>`, a drive's scalar, two arcs drawn from one symbol already count as one (`same_in_every_channel`).

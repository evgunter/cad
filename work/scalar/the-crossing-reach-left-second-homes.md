---
id: the-crossing-reach-left-second-homes
kind: issue
title: The crossing reach left second homes: decide_each beside Place::decide, two chart rectangles for one crossing
status: open
opened: 2026-12-04
priority: P2
---

Found by PR 8161's reviews. P2, design, one row.

- **`Place::decide_each` beside `Place::decide`** (`crates/geom-brep/src/curve_face/cross.rs`, `Place::decide_each` and `Place::decide`). `decide` reads the candidate alone and has two live callers: `crates/topo/src/boolean/face_reading.rs` `after` (the order of two inside meetings) and `crates/geom-brep/src/curve_pair/on_surface.rs` `meet` (a leg's section side, which now reads through `decide_each`; its own row is `work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`). Each says at its site why the candidate's answer is every candidate's; the type does not. One door that reads every candidate, with the candidate-alone reading a named case of it, would make the argument the type's. The name also collides with `topo::props::decide_each` (`crates/topo/src/props.rs:2893`), an unrelated parallel map.
- **Two chart rectangles for one line × chart crossing** (`crates/geom-brep/src/curve_face/line_patch.rs:1194`). The crossing's `rect` is the walk's cell, because `spline_trim`'s reader sizes its window by it and a closed rectangle of a few scalars read no side (`sweep::all spline_subtract_intersect_census::a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`). The closed region's rectangle is computed and dropped. So the advance bounds the crossing along the line and the rectangle bounds it on the chart, at two sizes. Either the trim reader takes a window it sizes itself, and the crossing carries the closed rectangle, or the type says the rectangle is a search cell and not an enclosure.
- `Period::near_by`, which the reviews listed here, is gone: PR 8161's fix pass reads the copy count (`Period::near_turns`), which `near` itself is now written on.

*2026-12-13:* `on_surface.rs`'s section side now reads through `Place::decide_each` (`work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`), so `Place::decide` has one live caller outside rows: `face_reading.rs`'s order of two inside meetings, solved under a `Through` pose.

*2026-12-14, evidence from the leg-reach unit* (work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md). `OnSurface::meet` now reads its section side through `Place::decide` at the candidate's point with the crossing's reach as the allowance (`geom_core::solved::decide_reaching_signed`), not through `decide_each`. Three more second homes it met:

- **The second spelling at an edge's own span ends.** `Along::decide_every`'s `Reads::Neither` (`crates/geom-brep/src/curve_face/cross.rs`) becomes `PlaceWhy::Reach`, then `MeetFault::Unsettled(Unsettled::Reach)`, which `crates/topo/src/region.rs` `landings` blocks as `RegionRefusal::CrossingUnread`. `geom_core::solved::decide_reaching` makes the same event, a reading whose two bounds disagree, a straddle escalation (`k_stats::straddle`), in band. One event, two classes.
- **`Place::point()` and `Place::value()`** (`cross.rs`), public and bare, are the candidate-alone doors: a reader can take a searched crossing's point or parameter with no reach beside it. `meet` still reads `Place::value()` for a meeting's place on the edge (the face's side of the edge there needs no reach: the edge's side of the leg's plane is proved one-signed over the bracket), and `Place::point()` for the point it hands on beside its reach.
- **`Proposal`'s doc and the reach charged about a candidate.** `Proposal`'s doc (`cross.rs`) says that at `f64` the candidate is an end, or the middle, of its bracket, while `spline_crossings` (`crates/topo/src/ring_path.rs`) charges half the piece's reach about it. The code is sound (the storing door and `cross.rs` take the advance's middle), so one of the two texts says less than the code does.

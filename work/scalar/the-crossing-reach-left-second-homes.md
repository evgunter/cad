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

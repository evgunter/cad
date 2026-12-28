---
id: a-spline-boundary-edge-drops-a-faces-depth-cover
kind: issue
title: census::depth_gap::face_read gives a spline boundary edge no piece, so a face bounded by one has no boundary cover at all and the census's depth gap reads only its carrier
status: open
opened: 2026-10-28
priority: P2
cost: M
---


Found by SECT step 1b's sweep for box rules that treat a spline's control
hull as no claim (PR 5894, 2026-10-28), and filed at the dual review's
ask.

## What

`topo::census::depth_gap::face_read` builds a face's boundary cover
piece by piece from each edge's box rule. `EdgeBoxRule::ControlHull`
(a spline edge) lands in the `NoSoundBox` arm and gives `None`, which
sets the whole boundary to `None`, so the face keeps only its
carrier's depth. A spline edge's locus lies in its control hull (its
weights are positive), so a piece exists. Step 1b gave the axial reader
the same hull (`boolean::boxes::AxialCarrier::Hull`) after the merge's
`face_reach` refused every union whose cylinder face a carried chord
bounds.

Not reached by SECT's rows: the cylinder × sphere booleans that build
chords refuse at the result gate's volume before the census reads a
body (`spiricarm/a-projected-boundary-on-an-analytic-chart-has-no-volume-lane`).
Not examined: whether the lost cover ever costs the census a decision,
or only a looser gap.

## Done when

A spline edge contributes its control hull as a boundary piece (or the
reason it cannot is stated at the site), and a row reads the depth gap
of a face bounded by one.

2026-12-24 (tracker clean-up): the code half is done: `depth_gap::face_read` reads the face's `face_cover`, whose edges `geom_brep::session_box::edge_cover` covers over their span, a spline's included, so such a face has a boundary cover. No row was found that reads the depth gap of a face bounded by a spline edge: the spline caps of `crates/sweep/tests/pair_doors_read_apart.rs` are bounded by lines, and `clearance.rs`'s `a_spline_edge_on_part_of_its_carrier_bounds_its_face_by_that_part` reads the window. That test is what is left.

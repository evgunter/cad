---
id: the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller
kind: issue
title: props' iso-rectangle and branch doors, Pcurve::is_non_iso_form, and topo's chart_iso classifiers and loop_pinches lost their only production caller with the curved lane
status: open
opened: 2026-12-06
priority: P3
cost: M
---



Found by unit 6's strand sweep (`rectangle-faces-move-to-the-chart-lane`, branch `tesslane/rectangle-faces`). The unit retires `mesh`'s curved lane, its route through the doors, and `walk::loop_polygon`; these public items of other crates were read in production only there, and are now read only by tests:

- `geom_brep::props::require_iso_rectangle` and `require_one_chart_branch` (`crates/geom-brep/src/props/curved.rs`; `iso_rectangle_sides` is called only by the first). Their rows in `geom-brep/tests` (`iso_rectangle_door`, `mesh11_arc_branch`, `mesh12_saturated_span`, and others), `topo/tests/mesh12_parse_vs_certification.rs` and `mesh`'s tests read them as facts about a body.
- `geom_brep::Pcurve::is_non_iso_form` (`pcurve_cache.rs`): the route's third fact; `mesh/tests/route_rows.rs`' `no_non_iso_form` reads it.
- `topo::chart_iso::{traversal_kind, TravKind, iso_side_starts}` (`crates/topo/src/chart_iso.rs`, re-exported at `topo/src/lib.rs`): the walk's classification; `geom-brep/tests` read `iso_side_starts`. `mid_azimuth` keeps a caller in `props/curved.rs`.
- `topo::loop_points::loop_pinches`: the route's pinch fact; `sweep/tests/pinch_faces_tessellate.rs` reads it.
- `topo::props::loop_edges` (`crates/topo/src/props.rs`): it flattens a loop for `geom_brep::props`' doors; its readers outside `topo` are now other crates' rows and `sweep`'s test support (2026-12-07, the fix list's F19).
- `tools/tess-meter/tests/{mesh5_probe,r1_mesh5_premise,r1_mesh5_reach}.rs`: review instruments that restate the curved lane's cone schedule (`grid_counts`); they now describe a retired lane, and whether they stay as a record or go is the same question.

Not this unit's: removing them changes two other crates' public API and moves their rows, and `props/curved.rs` is NEARPOINT's and SPIRICARM's ground (`scripts/work.py territory`). The question is whether each stays as a door a caller may still want (props' shape facts are asked by rows that pin a body's statement) or goes with its rows.

## Merged from `sphere-rim-level-cosine-cancels-near-a-pole` (2026-12-24)

If `require_iso_rectangle` stays, it owes a fix: `sphere_boundary` (`crates/geom-brep/src/props/curved.rs`) recovers a rim level's cosine as `√(1 − s²)`, which cancels near a pole. A rim within about 1e-8 rad of a pole on a sphere of radius 1e3 carries up to 1e-5 m of rounding into `level_gap`, against a band of 1e-9 m. The cure is to carry each level as its `(axial, radial)` pair from the geometry. If the door goes, this goes with it.

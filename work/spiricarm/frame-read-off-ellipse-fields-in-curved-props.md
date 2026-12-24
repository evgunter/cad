---
id: frame-read-off-ellipse-fields-in-curved-props
kind: issue
title: props/curved.rs spells an ellipse's semi-axis frame from Curve3::Ellipse's fields instead of Conic::semi_axis_vectors
status: closed
opened: 2026-10-14
closed: 2026-12-24
priority: P3
cost: E
---

Found by the review of PR 5058 (`cleave/carrier-cross-one-curve`),
which added `geom_brep::Conic::semi_axis_vectors` as the one spelling of a
conic's semi-axis frame `(semi_u·u_ref, semi_v·v_ref)`.

`crates/geom-brep/src/props/curved.rs`, the ellipse arm near the
`let (a, b) = (u_ref * major, n.cross(u_ref) * minor);` line,
destructures `Curve3::Ellipse` field by field and re-spells that frame.
Reading `Conic::of(&e.carrier)` and `semi_axis_vectors()` there gives one home
for it, and drops the read of `Curve3::Ellipse`'s field names, which
PR 4861 renames.

Moved from CONEARM to SPIRICARM on 2026-11-20, by `git mv`, when CONEARM merged into SPIRICARM: CONEARM held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one SPIRICARM carries.

## Closed (2026-12-24, tracker clean-up): fixed

No ellipse arm in `crates/geom-brep/src/props/curved.rs` re-spells the
semi-axis frame now: the `(u_ref * major, n.cross(u_ref) * minor)` line
is gone, `cone_edge_length` reads `Curve3::conic()`, and the winding
reader takes the ellipse's own `axis()`.

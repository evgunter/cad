---
id: ssi-section-and-box-cut-relate-nets-to-vectors-by-count
kind: issue
title: ssi: certify's refined_net takes a net beside its knot vector and relates them by count
status: open
opened: 2026-10-10
priority: P4
cost: E
---


Found by the `coefficient-vector-pairing-survivors` fix-pass sweep
(NURBS, PR 4485): the shape that unit closed elsewhere — a coefficient
array beside a knot vector, or beside a span, related by length alone.

- `crates/geom-brep/src/ssi/section.rs` `Pieces::enclosed(kv, control,
  weights, …)` and `SectionReader::of` (its `pub(crate)` door, called
  from `ssi/one_arc.rs` with a row curve's parts): the homogeneous
  channel `h` and the weights `w` are built beside `kv` with a
  truncating `zip`, so a short `control` or `weights` silently drops
  coefficients before `CurvePlan::apply_certified` reads them.
- `crates/geom-brep/src/ssi/enclose.rs` `bezier_on(line: &[[Interval; 4]],
  span: Span, …)`: a slice beside a `Span`, refused when
  `line.len() != p + 1`. Its caller `NurbsBoxes::cut` reads `pts` and
  `nv` beside a `SurfaceWindow`, the count relation held by the
  struct's construction.

Disposition: take the curve (whose constructor checked the counts) or a
pair minted once at the door — `RationalCoeffs` for the section's
`(h, w)` lines, a `CoeffWindow`-shaped window of the four-channel line
for `bezier_on` — and delete the `zip` truncation and the
`len != p + 1` refusal with it.

## `bezier_on` retired (2026-10-14)

`nurbs/cut-becomes-restriction` retires `bezier_on` and the cut's
`pts`/`nv` reading (`NurbsBoxes::cut` is `CellNet::cut` now): a cut
restricts the cell's formed quotients (`Grid::restricted_along`), whose
line lengths are the grid's own, so the second bullet above is moot
and no new instance replaces it. The section's `(h, w)` lines stand.

## Merged from ssi-certify-refined-net-takes-a-curves-parts-beside-its-vector

`refined_net(kv, weights, coords)` (`crates/geom-brep/src/ssi/certify.rs`) takes a carrier's parts from its one caller, `box_chain`, and refuses a wrong count. It returns the refined vector beside its channels, and `box_chain` pairs them again behind an arm its own comment calls unreachable. Take the carrier, whose constructor checked the counts, and return the channels as one pair over the refined vector, deleting the count refusals and that arm.

## The section's half is done (PR 11476, 2026-12-26)

The section reader's two arithmetics take their weights from one function,
`matched_weights`, which answers `None` where the controls or the weights
are not one for each of the vector's controls. So a short one is refused
and no longer dropped. No type holds the net: a struct of it would be a new
holder of `f64` weights, which C6 counts down
(`scripts/gates/knots-f64-interim.sh`). What is left is `refined_net`. Its one caller is `CoverBase::of`,
which PR 11224 (`sect/fitted-spans`) edits, so take it after that lands.

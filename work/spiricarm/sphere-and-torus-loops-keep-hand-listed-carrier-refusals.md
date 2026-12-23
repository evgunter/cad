---
id: sphere-and-torus-loops-keep-hand-listed-carrier-refusals
kind: issue
title: Sphere and torus loops keep hand-listed carrier refusals beside their charts' reads
status: open
priority: P3
cost: E
opened: 2026-12-09
---


Found by PR 8812's delta review (2026-12-09). PR 8812 moved the four iso
parses' carrier matches into per-family chart reads (`IsoChart`,
`RuledChart::read`, `RoundChart::read` in
`crates/geom-brep/src/props/curved.rs`), so those parses can no longer
hand-write a non-read list. The same rule was not swept over three other
sites in that file:

- `sphere_loop` (curved.rs ~:4470) writes its own
  `Nurbs | Spiric | Periodic => Unimplemented` list and
  `_ => SphereLoop{"sphere boundary edge is not a circle"}`: the
  literal `RoundChart::read`'s `not_circle` uses, under a different
  variant, and without reading the on-surface distance. So
  sphere × spiric is `Unimplemented` here and distance-read in `read`.
- `require_one_chart_branch` (~:946): `let Curve3::Circle … else continue`.
- `torus_chart_loop` (~:6394): a remaining `unreachable!` for a
  non-circle torus piece; `TorusEdge`'s circle could be carried into
  `TorusPiece` the way the fix pass carried `sheet_tip_closure`'s value.

**Class**: the `Ruled` proxy enum (~:533) is a blind spot for
`scripts/gates/cover-kind-match.sh`. A region read added later under
`Ruled::Line`/`Ruled::Circle` is a dispatch on the carrier's kind that
`cover_kind_match.py` cannot resolve, so closing the gate's census on
`Curve3` arms left an unguarded reader shape. The `IsoChart` doc
(~:472) also calls each family's `read` "the one home of its parses'
carrier match", which the three sites above contradict outside the
iso parses.

- 2026-12-23 — moved from VERDICT to SPIRICARM by `git mv` when VERDICT closed (`docs/doc-ledger/verdict-leaves-the-tracker.md`), id and body unchanged.

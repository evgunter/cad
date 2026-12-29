---
id: levers-read-a-whole-carriers-cover-where-a-span-is-consumed
kind: issue
title: Levers read a whole carrier's cover where an edge's span or a face is what the verdict consumes
status: open
priority: P2
cost: M
opened: 2026-11-14
---


`crates/geom-core/README.md` "Float rounding" builds a lever "only from
the geometry consumed", and `cover-levers` narrowed `geom_brep::Reach`
to the span. These levers still read the whole carrier's cover
(`Curve3::cover`/`Surface::cover`, then `ExtentBall::of_covered(..).lever()`),
each pinned as `whole` by `scripts/gates/cover-kind-match.sh`:

- `geom-brep` `props::curved` (ten sites: `require_one_chart_branch`,
  `cylinder_boundary`, `cone_boundary`, `sphere_boundary` and their
  neighbours): each levers a props edge's class margin at its whole
  circle's ball, though the edge (`e.t0..e.t1`) is what is classified.
- `topo` `chord_join::SectionCurve::lever` (and the lone ring's
  `bool_lone_ring_region_side` lever in `RimSide`'s arm): a closed
  section's whole conic. The lone ring IS its whole circle, so that site
  consumes the whole carrier; whether a section curve's departure
  consumes the whole curve or the chosen arc is the question for the
  first.
- `topo` `boolean::join`, `boolean::solid_contain` (two),
  `boolean::trace` (`plane_misses`, the whole carrier by C5's design),
  `separating` (a full section circle, whole by construction);
  `geom-brep` `curve_pair::pose`, `intersect`, `pair_section` (and
  `cylinders`, `torus`), `pcurve_cache`, `ssi`: carrier-pair readings,
  where the carrier is the operand and the whole cover may be what is
  consumed.

Each site that narrows moves its verdict (a shorter lever decides more
readily) and needs its own differential; each that stays says why the
whole carrier is consumed. `boolean::arcs::arcs_along` narrowed to its
edge's cover in `cover-kind-match-gate`. (boxes-cover7 lane)

2026-11-20 (SECT, `sect/rimside-retires`): the lone ring's
`bool_lone_ring_region_side` site above is gone with `RimSide`'s sphere
arm. A closed loop in a face is now sided by
`chord_join::loop_holds_outer`, through the island paths, and
`scripts/gates/cover-kind-match.counts` falls by one `whole` site in
`chord_join.rs`.

## Read 2026-12-26 (nothing run)

- `props::curved` (`crates/geom-brep/src/props/curved.rs`) now reads an
  edge's whole carrier in six places: `require_one_chart_branch`,
  `cylinder_boundary`, `require_cone_circle`, `cone_boundary`,
  `sphere_boundary` and `torus_classify`. In the last five the margin is the
  circle's normal against the chart's axis (`FaceRead::CircleAxisClass`), or
  its incidence (`require_rim_incidence`).
- `chord_join`'s lever is now the free fn `carrier_lever`, called by
  `SectionCurve::lever`. Its doc states why it is whole: a chord's candidate
  and an edge that would stand in for it lie on one curve, "so the two read
  one lever" (`arc_leaving_as` and `edge_is_paired_section`). So narrowing it
  to a chosen arc would have to keep those two readers on one length. The
  chosen arc is also what `arc_leaving_as` is deciding, so it is not known
  when the lever is read.
- The path `boolean::solid_contain` above is now
  `crates/topo/src/solid_contain.rs`.

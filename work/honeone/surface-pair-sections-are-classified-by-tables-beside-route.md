---
id: surface-pair-sections-are-classified-by-tables-beside-route
kind: issue
title: An offset chooses what two surfaces meet in once for each edge, so two edges on one pair can take different curves
status: closed
opened: 2026-10-14
priority: P1
cost: H
branch: honeone/offset-pair-section-once
closed: 2026-12-29
---

`[one-way.region]` (`docs/DESIGN.md`): which curve stands for a section is
chosen once for the pair in an operation, over everywhere that the pair's
faces can meet, and held. A reader that uses less of it takes its part and does
not choose again.

**What was wrong.** The offset doors chose once for each edge. `derive_edge`
(`crates/topo/src/replace_face.rs`) asked `offset_derive::section_closed`
(`crates/topo/src/offset_derive.rs`) for the closed form over a ball about that
edge (`moved_region`), and tried wider balls in turn (`region_widths`). It was so
for every pair whose closed form reads a region
(`geom_brep::pair_section::reads_region`): a plane against a cylinder, an
elliptic cylinder or a cone, and a cylinder or a cone against another.

**Where two edges part.** Each pose is a flat on a wall that a notch breaks in
two, moved by `topo::replace_faces_offset`. All three were built (2026-12-29),
and in all three the nearer edges and the farther ones choose apart, at
ε = 1e-9, 1e-6 and 1.37e-12.

- **A plane nearly parallel to a cylinder's axis: two curves in one finished
  body.** The short edges take rulings and the long ones the ellipse
  (`PlaneCylinderParallel`). A rod of radius `r = min(1e7·ε, 0.05)` about `+y`,
  over `y ∈ [0, 200·r]`. It is split by the plane through `(r/2, 0, 0)` with
  normal `(1, ε/2r, 0)`, and the axis' side is kept. The brick
  `[0.2·r, 2·r] × [0.4·r, 0.8·r] × [−2·r, 2·r]` is subtracted. The flat moves by
  `±r/10`. The rulings, run on to the far end, stand about `100·ε` off the
  ellipse's plane. The offset returns `Ok`, and the body finishes. The red test
  is on the branch `honeone/offset-two-choices-red`
  (`crates/sweep/tests/an_offset_chooses_a_pairs_section_once.rs`), not merged.
- **A plane nearly parallel to a cone's side.** The short edges take a parabola,
  and the long ones an ellipse, or a hyperbola where the plane leans the other
  way (`PlaneConeType`). The cone has `α = 45°`, its apex at the origin and its
  axis `+y`, over `y ∈ [s/4, 30·s]`. The plane is `n·x = −s/10`,
  `n = (cos ψ, −sin ψ, 0)`, `ψ = α ± ε/2s`; the notch is `y ∈ [0.6·s, 0.8·s]`
  down to `x = −0.05·s`; the flat moves inward by `0.02·s`. `s` is 1 at
  ε = 1e-6, 0.001 at 1e-9 and 1e-5 at 1.37e-12.
- **A plane within ε of a frustum's missing tip.** The near edges take the
  hyperbola and the far ones two rulings (`PlaneConeApexPair`). The cone has
  `α = 60°`, over `y ∈ [0.0125, 4]`; the plane is `n·x = −0.005` with
  `ψ = α − asin D`, `D = 0.005`; the notch is `y ∈ [0.025, 3]` down to
  `x = −0.05`; the flat moves out until it stands `0.06·ε` short of the apex.

The offset carries an open conic since PR 12078, and mints its arc again between
the moved corners. The second pose then builds and finishes where the plane
leans one way, with a conic's arc on all four edges, and whether they are arcs
of one conic was not read. Where it leans the other way it refuses the far edges
(`MovedEdgeCause::OffItsReading`). The third refuses its near edges in
`pair_over_its_span`, which reads two rulings over the new edge where
`derive_edge` read the hyperbola.

Each curve is within ε of the section over its own edge. The two are not parts
of one curve, so whatever takes them for that (a merge, a later cut, a box
walking the join) finds that they are not.

**What was built.** `PairSections` holds one section for each pair that an
offset moves an edge of, a plane's pairs included: the pose, the closed form's
choice, and the march where one is asked, read over one ball that holds all of
the pair's edges' balls. Each edge takes its branch or component from there.

- `arm_serves` and `neighbour_section` read the held pose.
- An open conic's arc is trimmed to the new edge's ends on the held conic
  (`replace_face::trimmed_to_its_ends`), and nothing is read again there. An
  edge outside the ball refuses as before (`inside_its_reading`).
- The second march over an edge's own ball is gone.
- The widths (`region_widths`) are read for all of a pair's edges at once.
- Where a corner lands past the ball, the pair is read again over one that
  holds the corner, for every edge of it.
- A cone and a sphere or a torus chose by the edge's own reach too. They are
  held the same way.

**No pose was found that built before and refuses now**, among flats that a
split cut and walls drilled through (the PR has the grids). By reading some can:
the pair's ball is up to about 1.4 times as wide as its longest edge's, so a
lean that the longest edge alone reads as just within ε is in the band for the
pair. A split refuses to cut a flat at those leans, which it reads across the
whole face, so the body would have to come from another door.

**One plane can be two surface records**, and a slot held by record then still
chooses twice: `a-pair-is-held-by-surface-record-and-a-split-gives-one-plane-a-record-for-each-piece`.
The poses above cut the flat before the notch, which gives it one.

**The tests** are the three poses above, in
`crates/sweep/tests/an_offset_chooses_a_pairs_section_once.rs`.

## The other readers

Each has a row of its own, and none is this one's to build:

- here: C5's choice of a formula in the band,
  `a-plane-near-a-cones-apex-refuses-where-only-the-formula-is-open`;
- inside the Boolean: `a-boolean-reads-a-plane-pairs-section-once-for-each-chord`,
  `the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach`,
  `the-sectors-read-a-plane-cone-pair-at-their-own-window`,
  `the-guard-reads-plane-cone-on-its-own-classifier`,
  `the-certificate-reads-a-held-plane-cone-pair-on-its-own-classifier`,
  `the-cone-pairs-decide-their-apex-where-no-face-holds-it`;
- in a split:
  `a-split-reads-a-walls-section-over-one-face-for-an-apex-germ-and-a-sections-angle`;
- at import: `import-chooses-a-pairs-section-once-for-each-printed-edge`;
- the two tables of kinds, `route` and `pair_section`'s `arm`:
  `the-c5-kind-dispatch-is-spelled-twice`.

`[one-way.region]`'s *Not yet* in `docs/DESIGN.md` links here for this list. It
goes when the rows above that choose a held pair again are closed.

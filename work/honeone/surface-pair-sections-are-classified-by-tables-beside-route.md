---
id: surface-pair-sections-are-classified-by-tables-beside-route
kind: issue
title: An offset chooses what two surfaces meet in once for each edge, so two edges on one pair can take different curves
status: dispatched
opened: 2026-10-14
priority: P1
cost: H
branch: honeone/offset-pair-section-once
---

`[one-way.region]` (`docs/DESIGN.md`): which curve stands for a section is
chosen once for the pair in an operation, over everywhere that the pair's
faces can meet, and held. A reader that uses less of it takes its part and does
not choose again.

**What is wrong.** The offset doors choose once for each edge. `derive_edge`
(`crates/topo/src/replace_face.rs`) asks `offset_derive::section_closed`
(`crates/topo/src/offset_derive.rs`) for the closed form over a ball about that
edge (`moved_region`), and tries wider balls in turn (`read_across`). It is so
for every pair whose closed form reads a region
(`geom_brep::pair_section::reads_region`): a plane against a cylinder, an
elliptic cylinder or a cone, and a cylinder or a cone against another. Of the
last, a pair whose rulings share no direction is chosen once, over the ball that
holds its whole section, unless that ball is more than thirty-two times as wide as the
edge's own.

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

**What to build.** The slot is there. `PairSections` holds one reading for each
pair, over a ball that encloses all of its edges' balls, but only marched
sections use it, and `pair_sections` leaves a plane's pairs out. Put the closed
form's choice in it too, and let each edge take its component from there.

- `arm_serves` and `neighbour_section` read the pair's pose over a reach of
  their own before the section is asked for. They read the held one.
- `replace_face::pair_over_its_span` reads a plane and a cone again over the new
  edge, and mints an open conic's arc between its ends from that reading. As a
  check that refuses it may stay, and the arc may be a trim of the held curve. It
  may not choose.
- A marched section that gives an edge nothing over the pair's ball is marched
  again over the edge's own. That is a second choice of the same kind. Either it
  goes, or the reason that it cannot part from the first is written there.
- `read_across` widens one edge's ball until the section is found. Over the
  pair it has to widen for all of its edges at once, or be dropped.
- The wider reading costs poses, as it did in a split
  (`a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused`): some
  that built will refuse in the band. Count them, as PR 11757 did.

Files: `offset_derive.rs` and `replace_face.rs` in `crates/topo/src`.

**One plane can be two surface records**, and a slot held by record then chooses
twice: `a-pair-is-held-by-surface-record-and-a-split-gives-one-plane-a-record-for-each-piece`.
The poses above cut the flat before the notch, which gives it one.

**Start with the red test** on `honeone/offset-two-choices-red`, which goes in
with the cure.

**Done** when an offset reads each pair of moved surfaces once, whatever the
number of edges, and that pose holds one choice.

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

`[one-way.region]`'s *Not yet* in `docs/DESIGN.md` links here. It goes when the
rows above that choose a held pair again are closed.

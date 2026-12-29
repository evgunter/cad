---
id: surface-pair-sections-are-classified-by-tables-beside-route
kind: issue
title: An offset chooses what two surfaces meet in once for each edge, so two edges on one pair can take different curves
status: open
opened: 2026-10-14
priority: P1
cost: H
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
holds its whole section, unless that ball is more than eight times as wide as the
edge's own.

**Where two edges part.** By reading; no pose was built. Take two edges at
different distances on one pair, as when a notch breaks a flat cut on a wall in
two:

- a plane within ε of a frustum's missing tip: over an edge far from the tip,
  two rulings stand within ε of the hyperbola, and over one near it they do not
  (`SectionPoseRead::PlaneConeApexPair`);
- a plane nearly parallel to a cone's side: a parabola over a short reach, and
  an ellipse or a hyperbola over a long one (`PlaneConeType`);
- a plane nearly parallel to a cylinder's axis: rulings over a short edge, and
  an ellipse over a long one (`PlaneCylinderParallel`).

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
  edge. As a check that refuses it may stay. It may not choose.
- A marched section that gives an edge nothing over the pair's ball is marched
  again over the edge's own. That is a second choice of the same kind. Either it
  goes, or the reason that it cannot part from the first is written there.
- `read_across` widens one edge's ball until the section is found. Over the
  pair it has to widen for all of its edges at once, or be dropped.
- The wider reading costs poses, as it did in a split
  (`a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused`): some
  that built will refuse in the band. Count them, as PR 11757 did.

Files: `offset_derive.rs` and `replace_face.rs` in `crates/topo/src`.

**It waits on SHELL's draft PR 12078**, which moves the open conics into the
same slot, renames its march, and rewrites `pair_over_its_span` to mint the
conic's arc between the edge's ends.

**Start with a red test**: one of the three poses above, with two edges on one
pair that take different curves. If none can be built, this is P2.

**Done** when an offset reads each pair of moved surfaces once, whatever the
number of edges, and that pose holds one choice.

## The other readers

Each has a row of its own, and none is this one's to build:

- here: `the-axial-offset-door-reads-a-cone-and-a-caps-section-once-for-each-edge`,
  and C5's choice of a formula in the band,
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

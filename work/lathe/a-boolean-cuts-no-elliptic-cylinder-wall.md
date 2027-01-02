---
id: a-boolean-cuts-no-elliptic-cylinder-wall
kind: issue
title: A Boolean refuses to cut an elliptic cylinder's wall with a body of plane faces
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: H
refs: [a-split-cuts-no-elliptic-cylinder-wall]
---

A plane's section with an elliptic cylinder is a section value
(`crates/geom-brep/src/pair_section.rs`), and a straight edge meets the wall
by certified roots (`geom_brep::curve_face::route`), so an operand of plane
faces and straight edges needs no new curve lane. What refuses it is
`boolean_arm_exists` (`crates/topo/src/boolean/reduce.rs`), wherever the
other operand's box meets the elliptic face. A body clear of the wall unions
with it and measures right.

Behind the roster these arms read a round cylinder alone, and each is to be
decided as it opens:

- `boolean/join.rs`: a one-site loop on a closed conic, which is a plane's
  cut of this wall and so winds round it; and the walls it tests as
  `Cylinder` (`cylinder_read`, the island's retrace);
- `boolean/slit.rs`: `bend_across`, whose answer here is the section's own
  curvature and not the way to the axis; the carrier's pose; the disc side;
- `boolean/trace.rs`: how far the wall reaches off a plane, the section's
  support in place of the radius. *Not a Boolean's arm*, as it turned out:
  `plane_misses` serves the trace of a draft alone
  (`crates/editor-core/src/trace.rs`), which asks it first of every face and
  refuses a leaned wall as unsupported;
- the ring lane, where a cut leaves a loop in the wall that meets no seam: it
  runs on arcs of a circle, so on the wall's round image and not by swapping a
  radius (`a-split-cuts-no-elliptic-cylinder-wall`, Traps). The split did not
  need it and left it here. A split of a wall that already has a hole in it
  does: it refuses `RingIslandUnread` where the hole stays whole in one piece
  (`a_cut_beside_a_hole_in_an_oval_wall_refuses_as_not_read`, whose row then
  holds the cut to its volumes);
- `bool_planar_chord_spec` (`chord_join.rs`), the planar side's chord, which
  refuses the kind `SectionUnarmed`. Its section is `plane_wall_case`'s, which
  reads the kind now;
- `link.rs`'s `RuledChord`;
- `boolean/glue.rs`'s `ruled`, a tangency glued along a ruling, now that
  `tangent_locus` reads the pair;
- `link.rs`'s `Round` and the census's touch reading, which read a distance
  from the wall that is the root of a quartic: **a typed refusal first, and a
  row**.

`offset_axial.rs`'s `surface_residual` answers poison for the kind and stays
so: only the offset doors read it, and they refuse the kind first.

**The risk is a quiet arm.** PR 10460's two MAJORs were lists of kinds whose
`false` or `None` read as "nothing here". Its second review
(`review-delta.md` on `lathe/review-10460`, section 2) took one group of
sites on trust, "`None` that its caller refuses on", because this roster is
shut. So this unit owes that group one line per site in its PR body, beside a
line for each arm above.

**Ovals that touch along one ruling and cross along others.**
`tangent_locus`'s contract puts each carrier wholly on one side of the other,
and two ovals need not be: its arm returns the touch and drops the crossing
(D4 of the same review). Decided here, since this roster is what hides it.

**The oracle is the shear twin**
(`crates/sweep/src/test_support/shear.rs`: `Shear`, `twins`, and
`body_of_planes` for a box or a wedge): a shear along the sketch plane keeps volume and keeps planes plane,
and takes a post extruded along a leaning vector to the upright one. So a
leaned post cut by a plane or a box is the upright post cut by the sheared
one, which the round lanes build today.

The pieces that were cut from this row on 2026-12-24, in the order that the
LATHE orchestrator set: `a-split-cuts-no-elliptic-cylinder-wall`, this row,
`a-round-edge-has-no-lane-against-an-elliptic-cylinder`,
`a-general-curve-on-an-elliptic-cylinder-has-no-lane` and then
`an-elliptic-cylinder-has-no-section-with-a-curved-surface`,
`two-elliptic-cylinders-on-parallel-axes-have-no-section`, and
`two-elliptic-cylinder-faces-are-not-read-as-one-surface`.

## From the split's lane

Read at `4db3b5f56`, under `crates/topo/src`, with nothing run: take each as
where to look.

**Four sites answer quietly today**, or say the wrong thing, and the roster
hides them:

- `boolean/reduce.rs`, `crossing_decision`: a line against any kind it does
  not name is `ConeRoots`, so a refusal at this wall would speak of a cone;
- `boolean/join.rs`, `closes_at_its_site`: through `reads_loop_side`, a kind
  that the ring lane does not read is "no", and its refusal blames the site;
- `boolean/join.rs`, `folds_back`: a wall other than a round cylinder answers
  `Retrace::Unknown` before its area is asked;
- `boolean/glue.rs`, `ruled`: a deliberate `false` for this kind. Once the
  roster opens, a tangency along a ruling goes unglued and nothing says so.

**The arms, in the order that a Boolean meets them:**

1. `boolean_arm_exists`, opened last.
2. `sector_face::resolve`, `vertex_section::read_kind`,
   `chord_join::{wall_section, plane_wall_case, section_reach}` read the kind
   since the split, and the Boolean shares them.
3. `boolean/reduce.rs`: `crossing_decision` above; an arc against the wall is
   refused at the frontier door, which is
   `a-round-edge-has-no-lane-against-an-elliptic-cylinder`.
4. `boolean/trace.rs`, a wall's reach off a plane: refuses, and no Boolean
   asks it (above). Its answer would be the section's support,
   `√(a²(û·n)² + b²(v̂·n)²)`; the round arm levers by
   `uniform_curvature_arm`, which is poison for this kind.
5. `boolean/slit.rs`: `bend_across` answers `None`, and the way to the axis
   would be wrong here (the curvature is `implicit_hessian_form / |∇F|`); then
   the carrier's pose and the disc side.
6. `boolean/join.rs`: the two above. `cylinder_read`'s `false` is true while
   the other operand is all planes.
7. `chord_join::bool_planar_chord_spec`: one line, since `section_case` reads
   the kind.
8. `glue.rs`'s `ruled`, above.
9. `node.rs`'s `is_wall` and `NodePair::of`, `link::Round::of`,
   `ring_path::Quadric::of`: `false` or `None`, true for nodes against planes.
   `Round`'s callers (one in `census.rs`, `round_face`) were not traced.

**What the ring lane needs** (`chart_island_winding`, `ring_path::Carrier::of`):
the round image. Map the wall, the loop's edges and the reference points by
`geom_brep::RoundWall` (`point`, `curve`); the side carries over, and a margin
is brought back to the wall before it is decided. The witness that waits is
`crates/step-import/tests/fixtures/elliptic-wall/pocketed_post_oval.stp`.

**Expect**: at `Interval` a leaning tool face mints the ellipse that
`a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-near-a-round-section` is
about, and at `f64` one nearly along the wall is
`a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds`. Try a
box corner inside the wall and a face through a seam vertex first. The two
faults that turned the split's rows red (`read_kind` answering `false`, the way
from the axis taken as the normal) have no row in a Boolean.

**The census after a split** (the review of PR 10910): on some halves that
build, `validate_pseudomanifold` with the half's own records is undecided where
the round twin's is not: 7 at ε 1e-6, `CensusUndecidable` between two near
walls of a leaned ring, and 2 at 1.37e-12, `CensusEscalated`. The uncut leaned
ring passes at 1e-6, in 68 of 68 poses. After three cuts an upright half can do
it too. A Boolean that ends in such a half meets the same reading.

## Done when

A box, a wedge and a leaning post of lines, each subtracted from, united with
and intersected with an elliptic post and a leaned obround across its wall,
match their closed forms: crossed whole, with a corner inside the wall, along
the axis, flush with a cap, and tangent to the wall. The round twin of each
keeps its answer to the bit, and the PR body gives a cut's cost beside its
round twin's, in counts of work.

## Closed

A body of plane faces and straight edges unites with, meets and is taken from
a leaned body (PR 10976;
`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`,
against the shear twin and against closed forms). The PR body has the line for
each arm and each quiet site. What moved from the lists above:

- `boolean_arm_exists` is asked of a **pair** of kinds, since this one is
  armed against a plane alone: a tool with a curved face is barred only where
  that face may meet the wall;
- one more quiet arm: `carrier_pair/verdict.rs` read a plane and an elliptic
  cylinder as no two kinds it knew, so a tool's edge on a ruling refused;
- the near-wall foot (`geom_brep::elliptic_wall::nearest`) serves every reader
  that stays within the wall's reach, and `distance` still answers `None`;
- `trace.rs`'s reach of a wall off a plane is the draft trace's, and still
  refuses;
- `tangent_locus` answers `Unread` of two ovals that touch along one ruling
  and cross along others, where it had answered the touch, and the glue door
  refuses on that: it had taken it for no touch, which the roster hides
  today.

What stays refused, each with its row: planes nearly along the wall
(`a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds`), some
sections at `Interval` near a round one
(`a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-near-a-round-section`),
and a face that touches a bore along its seam ruling with slanted ends, round
or elliptic
(`a-face-touching-a-bore-along-its-seam-ruling-refuses-an-invariant-where-its-ends-slant`).

**From IMPORTGATE, 2026-12-27**: an oval hole is now a body of
ours, and has to come back from our own STEP file. In a
flat wall, check it. In a spline wall it will refuse at import until
`crates/geom-brep/src/ssi/enclose.rs` has an enclosure for an elliptic
cylinder. Tried at 1e-9 and 1e-6: an imported oval post cut from a loft or
from a block refuses `CurvedPairUnsupported`, so nothing is lost today.

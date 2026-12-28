---
id: a-folds-arm-near-its-points-is-weighed-on-the-record-by-a-member-and-not-by-its-box
kind: issue
title: A fillet no shorter in radius than its walls' reach does not certify at a millimetre, since a wedge keeps on its record what bounded its reach
status: closed
opened: 2026-12-26
priority: P1
cost: M
refs: [a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound, an-eight-fillet-blocks-validate-costs-a-quarter-more-for-cover-reads-its-wedges-never-ask, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node]
pr: 11871
closed: 2026-12-27
---

**Measured by the review of PR 11730**, on main and on its head. A 45° turn
filleted at 0.5 m ± h, extruded 0.2 m, its flat side short enough that the walls'
points reach `k` radii from the seam's middle (`near<k>` in `probe/11730/r11730_docs.rs`,
branch `review/a-touch-is-one-question`); ε 1e-9, one leaf. The box builds with
nothing open and the drive refuses the leaf as `Parted`, without splitting it.

| k | alike to | parts from | what parts |
|---|---|---|---|
| 1.1 | ± 1e-3 | | |
| 1.0 | not at ± 1e-9 | ± 1e-9 | `ReachRead::FoldBinds`: Zero at the nominal, open over the box |
| 0.9 | ± 1e-5 | ± 1e-3 | `CoverRead::HoldsPoint`: Zero at the nominal, open at 4 of a wedge's 8 over the box |
| 0.5 | ± 1e-6 | ± 1e-3 | the same |

So it is any fillet no shorter in radius than its walls' reach, and two causes:

1. **The weighing of the arm.** `ReachBounds::above` (`crates/geom-brep/src/reach.rs`)
   decides `FoldBinds`, whether a fold's curvature arm is short of the points' reach,
   to know if it can do without a cover.
2. **Whether the cover holds the points.** Where the arm does not bind, the cover is
   read, and `topo/src/cover.rs` `holds_points` decides `HoldsPoint` for each.

Each puts its verdict on the record and drops its escalation. So a member records
what its box leaves open in silence. Both are among the sites of the P1 row
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`,
which has no document for them.

A touch of a contact is one question and leaves both off its record (`contact.rs`
`touch`). The other readings levered at a folded reach do not: a wedge's `sin θ` and
a tangent joint's second order (`dihedral.rs`).

**What does not cure it as it stands.** Without the weighing, every Zero reads a
cover. Of an eight-fillet block's 392 wedge Zeros, 196 have an arm that binds and
read none today. Reading at the arm first and at the cover only past it is cheap,
but then a box reads a cover where its member does not, and `HoldsPoint` parts them.
A wedge's reading asked as one question, as the touch's is, leaves both off.

**Done when** the document certifies whole at ± 1e-3 for `k` = 0.5, 0.9 and 1.0, with
a row.

## Closed 2026-12-27

**The documents certify whole at ± 1e-3** for `k` = 0.5, 0.9 and 1.0
(`crates/editor-core/tests/a_corner_rounded_to_a_tolerance_certifies_over_its_box.rs`,
the three rows beside short walls, in the slow set). A wedge's reading is not one question:
what bounds its reach from above leaves the record where it is taken, so every reader of a
reach through `ReachBounds` is cured with it.

- **The weighing of the arm leaves nothing.** `ReachBounds::above` takes the nearer of two
  sound bounds either way, and what is decided at it is on the record.
- **Whether a cover holds a point leaves nothing where it is decided, and stands where it is
  not.** At `k` = 0.5 and 0.9 it parted the records by its answer: both runs asked it, and the
  box left 4 of 8 points open, on a remainder of about 4h² between a rounded distance and a
  radius. Past an open distance the surface's own residual is asked, which decides every one
  of them (`topo` `cover::holds_points`). A point that neither decides is taken as held, and
  its escalation stands on every reading that rests on the cover, the ones that find it kept
  among them (`wedge_reach.rs`, `KeptBound`).
- **Whoever builds a cover says whether the residual may speak for it** (`cover::Built`): for a
  wall and a frustum, cut off at the feet of a boundary that holds the stored points, and for a
  whole sphere or torus. A sphere's or a torus's window is read off its pcurves, so a point of
  the surface may stand past it, and there the open distance stands. A frustum's distance is
  its slab's, so a vertex well off a cone may be off by the residual over a box and held by the
  distance at a member. That loses a bound and grants nothing.
- **What a cone's cover decides about its apex leaves nothing on a reach's record**, since a run
  whose arm is the nearer builds no cover. That needs that no definite sign is taken at the
  bound from above, and one reader took one: which side of a closed conic its disc is on
  (`boolean/slit.rs`, `disc_loop`), which now reads a length of the conic's own and no reach. Five other readers of a cone's cover still part by
  it: `a-boxs-lever-off-a-cones-cover-parts-by-what-the-cover-decided-about-the-apex`.

`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node` lists both
sites among those whose verdict is the answer's only trace. It is not one: a point decided held
over a box is held at every member, one that is open stands, and the arm is weighed between
bounds that agree wherever it binds.

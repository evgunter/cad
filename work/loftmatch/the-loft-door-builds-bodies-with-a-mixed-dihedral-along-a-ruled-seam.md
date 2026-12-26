---
id: the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam
kind: issue
title: The loft door builds bodies with a mixed dihedral along a ruled seam, which tier 3 refuses
status: closed
opened: 2026-12-14
closed: 2026-12-26
priority: P1
cost: H
branch: loftmatch/turning-seam-build
pr: 10888
---


Filed by EMBEDSMOOTH from the row that reads a spline face's wedge
off its jet (`work/embedsmooth/tier-3-reads-a-spline-faces-wedge-from-its-jet.md`).
Once tier 3 reads an edge beside a `Nurbs` wall at the wall's
parametric jet, a ruled loft edge whose dihedral turns convex → flat →
concave along its length refuses at rest as
`ValidationError::MixedDihedral` (`crates/topo/src/validate.rs:1397`),
D1's mixed-edge refusal. The by-kind exemption used to hide these
edges. The loft door still builds the bodies, so `loft_body` reports
them as `LoftError::NotFinished` carrying only `MixedDihedral` findings.

**Witnesses.** Each one probes the sign of `(n₊ × n₋)·τ̂` along the
seam, and that sign genuinely changes:

- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:398`
  `a_tilted_d_whose_arc_rows_step_back_builds_with_its_rim_ended_where_its_wall_turns`:
  bottom arc edge, +1.0 → −0.17.
- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:445`
  `a_tight_bend_tube_sweeps_from_any_start`:
  the middle section's ruled creases, −0.54 → 0 → +0.54. A
  piecewise-ruled kink is convex on the outside of the bend and concave
  on the inside.
- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:634`
  `a_tilted_circle_elbow_just_clear_of_its_tangent_builds`,
  and `:732` `an_elbow_reads_alike_from_every_spelling`: the rim arc,
  +0.41 → −0.27 → +0.81, where the axis passes close to the circle.
- `crates/sweep/tests/degree1_loft_slabs.rs`
  `an_arc_whose_end_corners_turn_is_one_wall_between_parted_struts`: the struts at
  the ends of an arc of 90°, 200° and 120°, whose corners turn from convex to
  concave and back. The seams that creased inside the arc have gone: a lofted
  arc is one wall.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs:544`
  the carvetail loft, whose joint turns +170° in one section and −170°
  in the other. It is built to fold, and is asked on fixture facts.

The helper `refused_mixed`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:55`) pins the
current state: the build goes through, and then validation refuses it.

**Open: what the door does with such a seam.** Two remedies, and the
choice between them is a design fork, to be weighed (one Opus and one
Fable designer, `docs/prompts/designer.md`) and put to Ev before either
is built:

- **The door refuses.** The loft door refuses the body before the
  build, with a reason of its own that names the section pair and the
  seam whose dihedral changes sign, and the witnesses re-pin to that
  refusal. The user then cannot loft these shapes at all.
- **The seam splits at its sign change.** The door splits the ruled
  seam's edge at each point where the dihedral's sign changes, so each
  piece is a convex or a concave crease (or smooth), and the body
  builds. That needs the sign change located to the band on a spline
  wall, which is the bound over a span that
  `work/embedsmooth/a-spline-faces-smooth-edge-walk-carries-no-drift-bound.md`
  owes, and it raises what the tangent point between the pieces is.

Either way the carvetail keeps its fixture-facts route, because it is a
deliberately folded construction.

## Merged from `a-loft-whose-wall-seam-turns-from-convex-to-concave-refuses`

The same refusal, met by a person twice.

- **Three sections** (PR 9820's lane): a circle of radius 1 in 6 arcs, a regular hexagon of circumradius 1, and a square of side 2 drawn with 2 added points, all started at -3π/4. The counts agree, the skin builds, and the body is refused at rest with `MixedStations::Sign { convex: 7, concave: 6 }`, four times. To reproduce, set the hexagon's radius to 1.0 in `three_sections_of_different_counts_come_to_one` (`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`), whose 0.7 avoids it (the file left the tree; `git show f89a44d0aeb:<that path>` has it). A probe over radii 0.7 to 2.0, four start angles and four orders built all 16 at 0.7, and at every other radius some order was refused (perhaps not all by this arm).
- **Two sections, by following the loft's own advice** (drive, 2026-12-23, main `0561d22df`): a 40 × 30 mm rectangle and a circle of radius 8 mm, 10 mm apart, the circle written as a split circle of 4 arcs. At phase 0 it is refused; at -135° it builds. The advice could give the phase that meets the other section's first corner.

The message names no edge, no phase and no twist, and "clearly creased or clearly smooth" is nothing a person can aim for by moving a section. A circle to a hexagon to a square is an ordinary duct, which weighs against the remedy that only refuses.

Not checked, in either case: that the refused edge is the seam between two neighbouring walls. The refusal does not say which edge it is, and the seam is an inference. The two-section case prints the sentence four times too, at samples 5 and 6, 6 and 7, 5 and 6, 6 and 7. Its drive script:

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
click "Add rectangle loop"
settle
click "width = "
type "40"
key Enter
click "height = "
type "30"
key Enter
settle
click "Add"
click "New profile"
settle
click "Add circle loop"
settle
click "Add"
click "Loft tool…"
settle
clickat 325 416
settle
clickat 422 456
settle
click "Commit loft"
settle
clickat 300 142
settle
click "circle"
click "split circle"
settle
click "radius = "
type "8"
key Enter
settle
dump
```

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

**Radius 0.7 no longer avoids it** (2026-12-24, PR 10499's lane).
`three_sections_of_different_counts_come_to_one`, with its hexagon at 0.7 as
written, fails on main at `d29b9aae7` (`:801`): the order rectangle, circle,
hexagon, drawn as outlines and followed as worded, is refused at rest, with
four edges convex on one side and concave on the other. So the statement
above that every order builds at 0.7 is false there. The row is in the slow
set. The cause is unknown and it is not bisected.

**Square to round to square at v-degree 2 refuses here** (2026-12-24, from
both reviews of PR 10667, matched by struts): "along an edge, the faces
meet at a corner at sample 3 and smoothly at sample 4 … too near to
classify", six times. Round to square to round at v-degree 2 builds, and so
does square to round to square at v-degree 1, unless the circle touches the
square's sides. Measured the same day: its seams do not change. They lie
flat at the middle section and come back to the same side, so no vertex
belongs there, and what it waits on is
`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`.

## Weighed (2026-12-24)

Ev approved it the same day (PR 10571). Two designers, one round, and a throwaway kernel probe. They agree, and
what they agree on is in DESIGN `[topology.conventions]` ("An edge ends
where…") and geom-brep's C7 ("A crease changes sign at a vertex…"). The
reports are on the branch `analysis/design-fork/loft-mixed-seam`.

**Three things can happen where the sign changes.** With `a` and `b` the
derivatives round the section of the wall arriving at the strut and the
wall leaving it: `a` and `b` point the same way (flat), opposite ways
(fold), or one is zero (pinch). The 40 × 30 rectangle to a radius 8 circle
of four arcs, 10 mm apart, by the angle of the circle's first joint, on
the kernel's own walls:

| | -30° (flat) | 0° (pinch) | 45° (fold) |
|---|---|---|---|
| where, as a fraction from the circle | 0.1565, 0.0535 | 0.2735, 0.2205 | 0.3185 |
| today, uncut | 4 `MixedDihedral` | the same | the same |
| cut there: tier 3 | passes | passes | **passes** |
| cut there: the census | passes | not run | refuses, `EdgeEdgeCross` |
| cut there: volume, mesh, one cut by a brick | all answer | not run | all answer, on a body that crosses itself |
| self-intersection certificate | `Uncertified`, no arm for the departure at a strut that closes | not run | `Violated` |

So the drive's case, a circle at 0°, is a pinch and goes on refusing. In a
numpy model of the whole range, -180° to -60° does not turn, -45° to -15°
is flat, 15° to 75° folds, 90° pinches, 105° to 135° is flat.

**For the build.**
- Decide flat before cutting: both walls' normals clear of zero, and
  aligned. `MixedStations::Sign` does not tell flat from fold today, and
  `MaterialPairing` reads what does. In band refuses.
- One operation cuts, called by whichever door gives the edge its
  description. The tilted D and the elbow turn on a cap's rim, so it is
  not the loft's own.
- The place need not be exact: at -30°, a cut 1e-5 of the strut away
  passes, and one 1e-3 away refuses as `Turn` on the piece that holds the
  true point.
- A fold or a pinch refuses in the loft's words: the two sections, and the
  side that runs opposite to the piece it is joined to. It offers a match
  that would build. No sample number is shown.
- The self-intersection certificate owes an arm for the departure at a
  strut piece that closes at both ends.
- Not reproduced: the circle, hexagon, square witness. See which edge
  turns, and how, before it is pinned.
- A sign that jumps at a knot of a wall, with no zero crossing of the sine
  between, reads `Contact::Crossings` where the two walls' knots there are
  one place, and `Contact::Mixed` where they stand a few ε apart
  (`work/embedsmooth/a-creases-sign-that-jumps-at-a-knot-is-unread-or-mixed-by-the-offset-between-two-knots.md`).
  Only the second is a finding, so whatever asks for the cut has to ask on
  both.

## Built (2026-12-24, `loftmatch/turning-seam-build`)

- **One operation cuts**, `topo::construction::Construct::part_at_changes`,
  after `geom_brep::WedgeWalk::changes` has told flat from fold and pinch
  on the whole edge. The loft hands it every rim on a cap, and every seam
  and interior rim that is not a row of both its walls. A fold and a pinch
  refuse as `MatchError::WallsFold`.
- **The table above holds in the kernel**, and so does the model's whole
  range, every 15 degrees. The two places at -30 degrees are 0.15624 and
  0.05338 of the strut from the circle, in closed form as built. A turn
  that leaves a strut's end does so with a body on each side of it, down to
  1e-12 of a degree, and beside the pinch flat, pinch and fold follow each
  other within 1e-8 of a degree.
- **The circle, hexagon and square: no seam turns.** At v-degree 1 the four
  edges are sides of the hexagon, where the slab below meets the slab
  above. Every order of the three builds at 0.7 and at 1.0. At v-degree 2
  the seams turn, some of them twice.
- **Square, circle, square at v-degree 2 does not turn.** Its seams touch
  flat at the circle and come back convex, so no vertex belongs there:
  `work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`.
- **The witnesses above build**: the tilted D, the tight bend and the
  elbows. More elbows turn than were known: the sine along a rim falls
  below zero beside the axis at every tilt, which the edge whole had left
  undecided and unmarked. The refined arc's body builds with its creased
  seams, so nothing refuses LATHE's defect any more
  (`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`).

Left: `work/loftmatch/only-a-lofts-edges-end-where-their-faces-turn.md`,
`work/loftmatch/tier-3-passes-a-fold-once-its-edge-is-cut-there.md` and
`work/embedwalk/the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces.md`.

**Which edges turn in the rectangle, circle, hexagon witness**
(2026-12-24, computed in numpy from the ruled walls through the sections'
points, not read off the kernel): four of the six arcs of the circle's
rim, where the two slabs meet, and no strut. Over those arcs the dihedral
runs from +5.8° to −23.5°, and the other two arcs keep one sign. The
kernel names four edges. So this one is a rim at an interior section and
not a seam between neighbouring walls.

## Closed

PR 10888. A flat turn ends the edge, and a fold or a pinch refuses
(`crates/sweep/README.md`, "A seam that turns"). Other doors are
`only-a-lofts-edges-end-where-their-faces-turn`.

# Review of PR 10537: a pinned loft's wall measures when it is cut or holed

Head read and run: `5c8d0c94ab`. Merge base: `45ba926907`. One full reviewer. All runs local, optimised
at level 1.

## Verdict

**No MAJOR. The change is right, and it can merge once MINOR 1 is dealt with** (the row for it is on
this branch, ready to take). Every enclosure I could reach holds my own oracle, at three tolerances. The
new test, though, cannot see the fault it most needs to.

## MINOR

**1. The new row passes with the chord on the wrong side of the chart.**
`crates/sweep/tests/a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume.rs:82`. Confidence: sure.
- Fault: walk the step out to the opposite side of the chart, along it and back, so that the lane
  measures another region. The row stays green.
- Why: at v-degree 1 a pinned polygon's wall is a flat triangle, and every body in the row gives the
  right volume for the wrong region. On my copy of the body the volume is right to the last digit and
  the area is off by 0.55 of 13.6. The row never asks the area. The likely cause is that the flux is
  read from a point of the wall's own plane; I did not trace the centre.
- Worth taking: `a_curved_pinned_wall_cut_at_its_rim_holds_its_volume.rs` here, a pinned circle with a
  notch and a window against a closed form. It goes red on that fault (1.7368 against 1.7580). It passes
  at 1e-6, 1e-9 and 1e-12, in 9, 25 and 89 s with other jobs running. It is in `all.rs` and still needs
  its line in the slow list of `.config/nextest.toml`.

**2. The step's charge has no row, and no body reaches it.** `crates/topo/src/props/quad_lane.rs:2315`.
Confidence: sure.
- All 96 steps logged over my bodies were charged exactly 0. With the charge dropped, every row near the
  change stays green.
- `a_step_is_walked_only_along_a_side_that_is_one_stored_point`, a unit row on this branch, covers the
  charge and the choice of joint.

**3. The RESTFRONT row is ranked too low and leaves out its worst case.**
`work/restfront/a-piece-of-a-pinned-wall-clear-of-its-collapsed-side-refuses-the-singularity-unread.md:8`.
Confidence: sure of the missing case, likely on the rank.
- The refusal and its cause are real: a spline chart has no door, so `door_side` answers `None` at
  `crates/topo/src/validate.rs:10123`. I got it at all three tolerances on a square, a circle and a
  curved pentagon.
- Missing: the **difference and the union** refuse too when the tool takes the pinned corner away.
  Repro: the row's loft, less a brick over the corner. A quarter-arc segment turned about its chord
  refuses all three operations when a brick covers one side of a plane across it.
- By the bands in `work/README.md`, verb breadth past the everyday shapes is P1. Cutting a corner off a
  loft is at least that.

## NOTE

**4. The step adds length to the perimeter that the boundary does not have.**
`crates/geom-brep/src/props/quad/trimmed.rs`, `Polygon::at` (`edge_len`). A step's length in space is
zero, and it is counted at the chart's top rate. The extent gate divides by the perimeter, so it errs
towards refusing, and only for a face near the tolerance in width. The rectangle lane counts no such
length. Sure of the mechanism; no body found that it refuses.

**5. A step across a corner shared by two collapsed sides is still read as one vertex**, so its bracket
stays wide. It is sound, and I found no body that has one. Sure.

**6. A cut through the pinned corner itself is not reachable.** The boolean refuses first
(`NormalAtSplineCrease`). When it is built, a fitted image that ends more than the band's zero off the
side falls back to the wide bracket without saying so. Likely.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | Only a side collapsed in fact | Holds |
| 2 | The enclosures hold | Holds at `f64`; `Interval` in part |
| 3 | The two lanes agree | Holds |
| 4 | Bit-identical with no collapsed side | Holds on what I ran |
| 5 | Orientation | Holds; one fault unseen (MINOR 1) |
| 6 | The filed row, the tube's design | Cause right, rank low; design sound |
| 7 | The arc wall row | Drop it |

1. The decision is `chart_singularity::collapsed_sides`, the kernel's one reading, on stored points with
   no band. With the corner 0, 0.3 and 0.9 ε off its axis the loft builds exactly one point there; at
   1.5 to 10 ε it refuses `CornerEscalated`; from 40 ε it keeps a short edge and the results equal the
   merge base's. Unequal weights, both ends collapsed, a step from one side to the other and a step of
   no length are in the unit row. A seam that meets a collapsed side was read, not run: `main` cuts such
   walls.
2. My oracle inverts the loft's own map, finds the wall by bisection along the tool's lines and
   integrates by Gauss; it calls no kernel code past the loft's section parameters. Bodies: square,
   circle, a pentagon through three unlike sections at v-degree 2, and a half-moon with two pinned
   corners.
   - Whole, notched, holed, joined, and as a void in a block (the reversed sense), volume and area, at
     1e-6, 1e-9 and 1e-12: no miss.
   - A notch 0.01 from the pin, the piece holding the pin, and half-space cuts of the square and the
     circle: every volume holds its exact value. The near notch refuses at 1e-6
     (`SplineCrossingUnsettled`).
   - `Interval`: every boolean refuses, so I sent whole walls through the trimmed lane instead. Square
     and pentagon hold at all three tolerances.
3. Whole square, circle, pentagon and half-moon, each through both lanes: all hold the same oracle, and
   the brackets overlap. The half-moon's one wall has two collapsed sides.
4. A warped loft and a lofted cylinder, whole, notched, holed and cut, three operations each: 60 of 60
   results equal to the last bit over three tolerances. Nothing refused there, so refusals are compared
   only by reading, as are recorded decisions: with no collapsed side the new code ends in the old hull,
   and `stretch_sup` and `exact_value` decide nothing.
6. The tube's design is sound as a sketch. The two slit chords must be exact translates by the period;
   it says so. Its last point is right: `trim_lifts`' one-loop arm (`quad_lane.rs:2060`) never asks
   whether the loop closes in its chart.
7. The arc row passes with the fix removed and under all six faults below. A hole in an arc wall is
   already held, in volume and area, by `a_pocketed_rational_wall_is_measured_and_meshed`. What it adds
   is a wall curved both ways and a slanted tool, which is not worth 46 to 194 s here. If LATHE wants
   it, it belongs with #10291's rows.

## Planted faults, ε 1e-9

"Near rows" are the PR's two suites and `pinned_corners_build` (14 rows).

| Fault | Near rows | My curved row |
|---|---|---|
| fix removed (joint hulled) | pinned row red | red |
| chord reversed | pinned row red (measure refuses) | red |
| chord dropped | pinned row red (measure refuses) | red |
| chord put before its edge | pinned row red (measure refuses) | red |
| chord round the other side of the chart | **all green** | red |
| charge set to zero | **all green** | green; unit row red |

The unit row goes red on each of four faults: the charge dropped, a side taken as collapsed by its
length, a step of no length walked, and the band's test removed.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first two matter most.

- **Three readings of one step (Q1, sure).** `trim_rectangle` (`quad_lane.rs:1707`) finds a
  collapsed-side step from the lines two images hold and their direction. `along_a_collapsed_side`
  (`:2290`) finds it from distances. The mesher has a third table (`mesh/src/trimmed.rs:3563`). The lift
  knows each joint, so the step could be a property of the joint that all three read. The PR says that
  it did not search the mesher.
- **The comment over the joint loop is now half true (Q2, Q4, sure).** "One bracket per shared vertex"
  (`quad_lane.rs:2243`) still says that hulling makes the walk close. The loop below it now does two
  things, and the case that is no vertex is explained only on the function further down.
- **One quantity metered three ways (Q1, likely).** How far a chart point is off a line, in metres:
  `stretch_sup` here and in `joint_defect`, `escape_meter` in `cover.rs`. Probably one of a class; I
  would look at each caller of `stretch_sup`.
- **Quadrature written again (Q1, sure).** `integral` and `root` in the arc row join
  `common/donut_slices.rs:60`, `a_rim_in_a_face_beside_a_resting_ridge.rs:81` and
  `the_cone_poses_read_elsewhere_build_through_their_door.rs:105`. My row adds another. The suites want
  one home for a Gauss rule.
- **"Records no decision" (Q2, unsure).** The doc argues that a comparison with `band.zero()` is only a
  choice between enclosures. True for the volume, yet the same choice settles whether `mass_properties`
  ends `Met`.

## Not done

- The PR's own list of suites was not re-run, nor sweep's or topo's whole set.
- `lathe/loft-probe`'s one-wall circle, so the body whose half-width was 20.7 is not reproduced; mine is
  `main`'s form of it, cut into quarter walls.
- No trimmed wall with two collapsed sides from a boolean: each refuses (`EdgeInFace`, or the filed
  row's refusal).
- The probe and the fault patch are not committed; the two rows are.

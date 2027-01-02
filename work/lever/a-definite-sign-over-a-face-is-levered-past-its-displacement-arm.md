---
id: a-definite-sign-over-a-face-is-levered-past-its-displacement-arm
kind: issue
title: a definite sign over a face is levered at its far distance from a point, which is past the arm of a turn about an axis through that point
status: dispatched
opened: 2026-11-30
priority: P1
cost: H
refs: [8239]
pr: 9767
branch: oneround/face-pair-door
---


## The finding

Found by the first review of PR 7931 (`oneround/whole-face-verdicts`), its
M-2; report at `analysis/oneround/whole-face-verdicts/review-report.md` on
branch `oneround/whole-face-verdicts-review`, commit `e876ea0b5`. It is on
main today: the base and the unit's head read alike.

`crates/geom-core/README.md`, "Float rounding", the consumed-extent bullet
(as PR 7634 words it, and before it): a verdict's lever "is the extent's far
distance from that point", and the lever bullet above it reads that lever
from below for a definite sign and from above for a Zero.

For a verdict on the turn between two faces' normals (or a face's and a
plane's), read at a point `o` of the face, the two differ at a point `p` of
the extent by `sin θ · dist(p, A)`, where `A` is the turn's axis through
`o`, not by `sin θ · |p − o|`. Since `dist(p, A) ≤ |p − o|`, the far distance
from `o` bounds the displacement from above: a Zero levered there is sound.
It does not bound it from below: on a face long along `A` the two differ by
the face's aspect ratio, and a definite sign levered at the far distance
says the faces part by more than the band where they are inside it
everywhere.

## Where it is read

- The split's whole-face mint, `splitting::parallel_face::face_alignment`
  on `FaceReach`'s two reaches from the vertex (PR 7931; on main the same
  reading in `splitting::rules`, rule (a)).
- The boolean's one-carrier read, `carrier_pair/verdict.rs`, over a ball
  enclosing both faces, read from above, which mints `PairVerdict::Apart`,
  a definite sign, at that lever.

## Demonstrated

`crates/topo/tests/review_wfv_probes.rs` on the review branch, at ε = 1e-9
and 1e-12, base and head alike:

- **Split** (`probe_hinged_slabs`): a slab top 100 along a side with a
  mid-side vertex, 1 deep; the plane hinged on that side and turned `k·ε`
  per unit of depth, so every point of the face is within `k·ε` of the
  plane. `k = 0` answers. `k = ±0.05` refuses `SliverSector` at margin
  5.0e-9 (0.05ε × 100). `k = ±0.5` refuses `ConsecutiveOnSectors`, rule (a)
  reading Oblique at 25ε to 50ε.
- **Boolean** (`probe_strip_and_tool`): a tool 80 × 0.6 resting on that
  strip, turned `0.5ε` per unit about the strip's side, the two faces within
  0.5ε of each other over both. `k = 0`: the door reads one carrier and the
  operations answer. `k = ±0.5`: the door reads `Apart(margin 2.5e-8)` and
  union and subtract, in both orders, refuse `Coincidence(CornerBound)`.

In each probe the outcome is a refusal of a body that has an answer. Whether
a false definite sign can reach a consumer that builds on it is not known.

## The question

What a definite sign over a two-dimensional extent holds, and what it is
read from, so that it is true of the extent; and what the consumed-extent
bullet then says. PR 7619 (the turn lever) already levers a definite sign
about a known line from that line; whether this is the same rule is part of
the question. Designers weigh it, then Ev (the sentence is Ev's: PR 7634,
"we'll see if the reviewers find any issues").

PR 7931 pins the probes' outcomes as rows that cite this item, so the fix
turns them red.

**On a curved wall (second review of PR 7931, NOTE-2; added 2026-12-01).** A cylinder of radius 1 and length 100, split through either end of its seam ruling by a plane that holds the seam and is turned 0.2 ε about it, under either normal: no point of the wall stands more than about 2c ε off the plane, and the split returns `Join(SectionInvariant { what: "tangent section chord endpoints coincide along the ruling" })`, base and head alike, at ε 1e-9, 1e-6 and 1e-12. Rule (a) reads the wall's normal apart at the wall's reach (about 100), `wall_graze` sends the On entry across on that Clear, and the join meets the null edge. Was pinned by `crates/sweep/tests/a_long_cylinder_grazed_about_its_seam_ends_on_the_joins_invariant.rs` (8 poses). Since U2a (2026-12-19) rule (b) reads the side off the wall's `SomeNonzero` claim: the wall is clear at a known point only on its material's side, and all 8 poses refuse `SliverSector { reading: ClearOnItsNeighboursSide }` at ε 1e-9, 1e-6 and 1e-12, a typed refusal where the graze's answer is still owed; pinned by `crates/sweep/tests/a_long_cylinder_grazed_about_its_seam_refuses_the_side_it_is_not_shown_clear_on.rs`. Since 2026-12-23 rule (b) asks each face beside the edge for an `AllOnSideOrZero` of its neighbours' side (`[topo.split-face]`), which this wall is, and all 8 poses land whole. Since 2026-12-28 the split answers a body all on one side of the plane before it reads a graze, so this cylinder is whole by that; one with a collar past the plane at its far end is cut there. Both pinned by `crates/sweep/tests/a_long_cylinder_grazed_about_its_seam.rs`. The mirror case has a reader: `reduce::parents_distinct_from` licenses an edge of one face as an arc on the other's carrier on the door's Distinct, read over the ball of both faces; not shown reached by a wrong pose.

**A cut ruling's graze is a Zero of the corner's neighbourhood acted on along the whole ruling (PR 7931's last pass, L3; added 2026-12-01).** `splitting::rules::RulingGraze` is minted by `apex_reading` along a bound out of a cone's apex. Where the bound is an edge of the face, the reach is the edge's and the graze is read over that ruling. Where the bound is a ruling the star cut the corner at (`Star::refine`: a halving, a quarter, an extremal ruling of the plane), the reach is the corner's arm, the lesser of its two edges' reaches, and the ruling runs on in the face past it. The type does not hold which, and its three consumers (rule (a)'s `KnifeEdge` refusal, `wall_graze`, `tangency_readings`) act along the whole ray either way: an every-point claim proved on a set that does not hold the extent it is used over. No wrong answer from it was found and none ruled out. PR 7931 says so in the type's doc and leaves the lever; this unit makes the verdict hold what it was read over, or reads the ruling's own reach in the face. *Gone since 2026-12-23*: `RulingGraze` and `apex_reading` are removed, and the wedge along a ruling is read from above over the face and from below at a point known to lie in it.

**The strip on a body, at the dihedral wedge (both reviews of PR 7262, the turn lever; added 2026-12-01).** A prism 100 long that turns by ε/2 between two sides 1 wide: the sketch door merges the turn and `topo::subtract` refuses it (`bool_chord_side`), but `topo::test_support::prism` (Euler operators, then `certify_edge_spec`) builds it, with the hinge stored an `Intersection`, `edge_wedge` reading `Crease` at margin 2.5005e-8 and `validate_geometric` passing, where no point of either strip stands more than 5e-10 off the other's plane. The lever is 50.0099990002, the distance from the hinge's middle point to the far vertex, on main and on the unit's head alike (the unit's bound from below is main's `reach_over`, unchanged). The second reviewer's pose says the same at θ = 8e-10 and 8e-13: `Crease Convex` at margin 4.0e-8 and 4.0e-11 with the true stand-off below the zero band, and the finish passes. Probes: `oneround/turn-lever-review-r1` (`crates/sweep/tests/review_turn_lever_r1_*`) and `oneround/turn-lever-review-r2` (`crates/topo/examples/r2_strip_probe.rs`). **Every one of the turn-lever door's nine decisions serves its definite sign so:** at a distance from a point, which is no known point's stand-off, proved neither as every point past the band nor as apart at a known point. Levering from the line the turn is about is PR 7619's step 2.

## Answered, and what this row now is (2026-12-04)

Both questions on this row are answered by Ev: what a definite sign over an extent is (PR 7948, approved 2026-12-01, its wording accepted 2026-12-02) and what the claims are called (PR 8214, 2026-12-04). So this is a unit to specify, not a question: the three claim types (`AllZero`, `AllNonzero`, `SomeNonzero`), each holding what proves it and minted only by what proves it; `decide_across` returning the All types; the face-pair door's two-carrier answer as `Two(SomeNonzero)`; and every site that today mints a definite sign over an extent from a tilt times a far distance, or from a datum of two carriers alone, re-read (a bound from below over the cover, or a known point's own stand-off) or refusing. It moves decisions: every body whose outcome moves is counted, and a class that newly refuses is reported to Ev before it lands (PR 7140). Its site list is being scoped on the level base before it is cut and dispatched.

## Scoped, and the claims in code weighed (2026-12-04)

**The scoping** (read-only, on `origin/oneround/ev-definite-sign` at `f57f3e0907`; nothing built or run) found the class at 264 production hits of `Margin::{levered, levered_at, bound_levered, sagitta, levered_inv, over_lever}` and 18 production calls of `geom_core::k_stats::decide_across(_reported)`, in thirteen site classes, and proposed a cut: the types and doors first with no site converted, then point stand-offs per carrier kind, the face-pair door (after the verdict/use unit), the split, the wedge on a line hinge (after turn-lever), corners (after sector-departure), STEP import's `faces_run` and the offset doors, the spline lanes, and `Holds` / `Differs` last. A disposition then read every one of the 149 levered definite signs the scoping had left unclassified: 41 are a tilt or curvature times a far distance decided past the band, 66 are no claim over an extent (parameter orderings, orientation picks, aperture guards), and the rest are bounds over a cover, known points' stand-offs or datums of two carriers alone.

**Where a false definite sign reaches a consumer that acts on it**, plainest first (the disposition's ranking; each read at its function, readers further downstream not followed): `topo::splitting::join::line_pairs` (`split_join_face_line`, this row's case exactly, with a face vertex in hand); `geom_brep::intersect::ruled_parallel` (sends plane and cylinder to a tilted ellipse where the reach sees rulings); `intersect::plane_cone_section` (`pn_apex_section` builds two generators within band of each other); `cylinder_axes_parallel_reported` into `pair_section::cylinders::decide_stance`; `topo::boolean::section_cert::{cone_plane, cone_cone}`; `chord_join::arc_leaving_as`; `curve_face::pose::curvature`; the SSI's transversality reads; `props::curved::require_one_chart_branch`; `curve_pair::pose::{route, line_line}`; `boolean::arcs::arcs_along`; the parity counters in `solid_contain`, `ring_path` and `boolean::trace`; `profile::path::resolve_taken`.

**Findings on the way, to be fixed by the unit that converts each site:**
- `intersect`'s `pn_apex_section` passes `Margin::levered(discr, extent).value()` as `decide_across`'s DATUM (and `apex_gap` as its swing): a tilt times a lever inside the door whose floor is only a bound from below if its datum is a reading. Both designers read it.
- More `decide_across` callers hand it a rounding charge than the scoping's four (`ST_GAP`, `APEX_ON_TORUS`, the join's arc-clear and `off_conic_slack`): `pair_section::cones::read_across` and `st_coaxial_tube` too. Their answer is one number's band verdict, a `Sign`, and no claim over an extent.
- `Margin::sagitta` (κL²/2) bounds a circle's sagitta from BELOW (r − √(r² − L²) ≥ L²/2r), so a Zero decided at it is no `AllZero`. The site is `topo::splitting::rules` (`Margin::sagitta(kappa, extent)`). Whether its Zero arm is acted on as every point Zero was not read; the unit that converts the osculation sites reads it and fixes or files.
- The both-bounds families (`LeverBounds` with `decide_at_lever`; `ReachBounds` with `decide_at_reach` on `oneround/turn-lever`) exist to serve a definite sign at a bound from below. Under the approved text that proves a claim only as a known point's own stand-off, which the Some door reads directly, so they retire as their sites convert.

**What the claims are in code** was weighed by two designers over three rounds and is with Ev as PR 8239 (`oneround/ev-claim-types`, on PR 7948's branch): concrete types in `geom_brep` made by two doors (an All door that works out its bound from the extent, the cover's own range of the stand-off first; a Some door that reads one known point's stand-off), every other deciding door returning a `Sign`, a first unit that builds all of it and converts no site; four changes to the consumed-extent bullet. Left to the first unit's implementer by both designers: whether a claim holds its reach shared or borrowed (`PairVerdict` is `Copy` and stored), and the signed line form a corner is held against. The section classifiers (the ranking's second to fifth) wait on the Open item that PR adds: what a section's class holds its reach against.

The reports: the scoping, the disposition and every designer reply are in the orchestrator's working directory (`~/.local/share/cad-work/oneround-forks/dsu/`), and the designers' on `analysis/design-fork/the-three-claim-types-in-code`. Recorded at 20:13Z.

- 2026-12-21 (SECTCONE U4, `sectcone/turn-lane-retires`): The join's arc-clear and `off_conic_slack` are gone (`join::travel` with them): one `decide_across` caller fewer.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-22: `dispatched`. Both demonstrated defects are in flight on `oneround/ev-definite-sign`: the split's whole-face mint on a plane face landed there (PR 9598), and the boolean's one-carrier read is PR 9767. The split's reading of a curved wall is its own row, `parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`. This row closes when the branch reaches main.

## For the face-pair door's unit (2026-12-18, from the claim types' review)

Each claim holds a clone of the carrier it was read against
(`geom_brep::claim`, `AllZero::against`), and `AllNonzero::at` clones it
again into the `SomeNonzero` it makes. That is small for the analytic
kinds and an `Arc` for a spline, and nothing reads claims at scale yet.
A face-pair door that mints one claim per face pair should weigh it:
the carrier shared (an `Arc` in the claim) or named by key.
- 2026-12-24 (PR 10639): of the split readers named above,
  `parallel_face::face_alignment`, `rules::wall_graze`, `tangency_readings`
  and the osculation site with its `Margin::sagitta` are removed. A split
  asks a face's own claim over its region, or the wedge of an edge
  (`[topo.split-face]`, `crates/topo/README.md`).
- 2026-12-25 (SCALAR, by reading): how long that arm is can turn on how much work was allowed. A sphere's, a torus's or a spindle's face whose loops spend `STRETCHES` or `TURN_HALVINGS` (`crates/topo/src/cover/stretches.rs`) keeps a looser cover, and `face_balls.rs`'s ball of it is the arm of `carrier_pair/verdict.rs`. So two torus faces in band at the tight arm can read `Apart` at the looser one. Both constants are marked `unsettled` on this row, and are caps once a definite sign is not read off an upper bound. How closely a spline's cover fits (`SPLINE_PIECES`, `crates/geom/src/cover/readings.rs`) reaches a definite sign the same way, at the region an edge's moved pair is read over (`replace_face.rs`, `offset_axial.rs`), though that count always runs in full.
- 2026-12-25 (SCALAR): **a consumer that builds on a false `Apart` is known**, which this row left open. PR 11161's gate asks whether an op joins two pieces of an operand that rest on each other along a curved face (`opposed_rest`, `crates/topo/src/census.rs`). At its reviewed head it took `PairVerdict::Apart` for "no shared area", and the op returned `Ok` with the seat left as a sheet of no thickness. The first two scenes found, at the default ε, 1e-6 or 1.37e-12: a washer in a slowly tapered hole, both walls drawn from one `r = 1 + s z`, whose rounding moves the apex by about 1/s² as much; and a coin of radius 1 and height 0.02 turned by 10 to 40 ε in its bore, no point more than 0.4 ε off. Two more from its full review: a cone of slope 1e-5 against a cylinder, which the door answers `Apart` as two kinds, at most 0.5 ε off; and two **planes**, a bar 7.8 × 0.08 on a bar 8 × 0.1 turned 20 ε about their length, at most 0.8 ε off, since the ladder is read over the ball first and the faces only after a One. The gate is being changed to part a pair only on a known point of one face past the band from the other's surface. That reading goes when the door itself answers `Two`.

# Review of PR 10741, slot a (head 9081f867)

**Verdict: APPROVE-WITH-FIXES.** No wrong in/out answer, no wrong body, and no body that built on the base and refuses now was found. Fix before merge: M1, M2, M3. I saw nothing of the other review.

Probes: branch `lever/corner-side-2-review-a` (fef0ffe7), tests only, four commits on the head. Two of its rows are red on the head on purpose (they show M3 and N1).

## Findings

**M1 (MAJOR) A cusp's outside is cut into two exact half turns, and the Boolean then reports a broken kernel invariant.** `geom-brep/src/sector_shape.rs`, `close_shape` (:734).
A reflex corner whose two edges leave along one tangent gets a single cut at `-(own + next)`, so each piece is exactly 180°. The module doc (:66) promises pieces "each < 180°", and `fate.rs::bisector` rests on it. The result is `ClassificationInvariant { "a sector a half-turn wide reached the fate reading, whose bounds name no inside" }`.
DEMONSTRATED by `sweep` `review_a_corner_bodies` (prisms with an arc side, meeting at a corner): 20 ops at ε 1e-9, 40 at 1e-6, 20 at 1e-12. The base refused all of them as `Escalated Corner(Straight)`. So refusal goes to refusal, but the new one is untrue and blames the kernel.
Planted check at 1e-9: cutting such a corner in quarters, as a full turn is, removed all 24 cases of that count (this message and its two companions) in the pose set I had then: 14 built right, 10 became `LineMaterialUnread`. My crude version also cost 8 builds in the poses with tangents 1e-6 past each other, so it is evidence of the cause and not a patch.
Other invariants on ops the base refused as `Corner(Straight)`, at 1e-9: 12 "every sheet of a line cone abstains", 6 "two crossing germs", 4 "odd number of surviving crossing records". The first kind stays with quartering; I did not trace it.
`a_close_corner_turns_as_its_edges_stand` pins the single cut.

**M2 (MAJOR) A `topo` row green on the merge base is red on the head.** `euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it`, at ε 1e-9.
The head adds one finding: `PinchCornerUnread { face: 2v1, vertex: 3v1, why: Direction }`. DEMONSTRATED: the row alone, base passes, head fails. It is in the slow list, so the reported fast runs could not show it. The body under test is invalid either way.
`Unread::Direction` out of tier 3's pinch is also a refusal that "What refuses now" does not list. Whether the reading or the row should move is the author's call.

**M3 (MAJOR) Two gentle oblique cuts of a shaft that cross just past the point refuse `Budget`, half of all pairs, and neither the body nor the tracker says so.** `claim/edge.rs`, `by_wall` (:1010 and :1061).
An ellipse has no second wall, so `from_edge` always answers `Unread` for it. Once the departure starts past a crossing, the stretch before it is never bounded, whatever its size.
DEMONSTRATED by `two_cuts_of_a_shaft_a_hair_off_tangent_read_their_side`: unit shaft, leans within 55°, 88 pairs per angle.
- ε 1e-9: tangents 1e-8 to 1e-6 rad apart, 44 of 88 refuse. What they stand the other way first is under half a zero.
- ε 1e-12: 1e-5 rad apart, 43 of 88 refuse, though there the first side alone is more than 20 zeros deep.
- Exactly tangent, and up to 1e-11 rad at 1e-9: all read.
A print at :1061, at two angles per band, showed that all the `Budget` refusals there come from it.
`two-curved-edges-in-no-common-plane-have-no-side.md:31` says only the steep pairs refuse "and the rest read their side"; the body says "all tangent". Both are untrue for these. A ridge meant to touch a shaft and off by 1e-16 m gives about 1e-8 rad, so rounding reaches it. No body shown: the pierce refuses first, as the PR's own row on that wedge says.

**N1 (MINOR) A departure can be answered where the edge first stood nearly 2ε off the other way.** `curve_face/carrier_distance.rs`, `dips` and `walked_off`.
`dips` bounds the dip past the end's own height, and that height, up to ε, is never added. `departure`'s docs and `Departed::Off` promise no more than the band's zero.
DEMONSTRATED by `a_dip_adds_to_its_ends_own_height`, seed 5: 902 of 2,100 poses; for one, end 6.4e-7 and dip 9.1e-7 at ε 1e-6, so 1.55 zeros. The base passes that row. With the end's height added it passes on the head. Under 2ε, so inside the band; no body goes wrong by it.

**N2 (MINOR) No row in `topo` holds the `Over` answers, or several others, of the readers.**
Planted together: `Over` read as nothing in `runs_into`, in `sector_overlap`'s last rung, in `meets` and in the fate cut; `OneBound` as `false` in `runs_into`; `Along` as outside in `slit.rs`; `Along` as inside in the census's cones. DEMONSTRATED: 4,793 `topo` rows passed. The only reds were five: four red without the plants too (M2, N3 and two red on the base), and `three_pieces_near_tied_read_their_differences_derivative`, which is red on the clean head at the same seed (0x9905).
About 1,340 rows had not run when I stopped it, `section_cert` and `near_run_bodies` were left out, and `sweep` was not tried. Claim 4 rests on reading only.

**N3 (MINOR) A gate row gains a stray.** `star/corner.rs:39` (`face_at`) calls `Body::face_surface`, which `live::tests::the_public_surface_door_is_read_only_outside_the_crate` forbids inside the crate. Red on the base for `props.rs` alone; the head adds this file. DEMONSTRATED by running it on both.

**N4 (MINOR) `OneBound` refusals are not in "What refuses now".** `Corner::meets`, `runs_into`, `sector_overlap` and `slit.rs` refuse a corner whose bounds run together, where the base answered. BY-INSPECTION; no body found.

**N5 (MINOR) Live docs still describe what was deleted.** BY-INSPECTION.
- `docs/predicate-dimension-audit.md:355-373`: a corner read "across a gap" through `read_off`, which is gone. The PR edited the row list inside that paragraph and kept the claim. It also says `pm_census_wedge_straddle` decides, where `rows.rs:607` says it never records.
- `docs/K-REPORT.md:4098`: `EdgeReach::placed_at` in the present tense.
- `wedge_holds_tied`: `work/restfront/the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties.md:16` (open) and `work/censusread/a-census-overlap-corner-reads-a-tied-corner-at-first-order.md:18,33,38`, whose proposed fix is to hand that function something.
- `bounds_overlap`: the title and body of `work/splice/the-identity-clause-reads-two-zero-angle-sectors-along-one-ray-as-overlapping.md` (open). Its defect may be gone with the function.

**N6 (NOTE) The body leaves out what the PR gains.** Of my bodies the base refused, several hundred per ε now build at the right volume (table under claim 9). The gain is worth stating, and it means "no body goes from refused to valid" holds for the suites only.

**N7 (NOTE)** `corner_holds` returns `Along(First)` without reading the second bound. An edge along both answers `Along(First)`, never `OneBound`. `Holds`' doc does not say so.

**N8 (NOTE)** `sectors.rs::unproved_bend` lets `On` stand for an unread curve tied to second order, with no refusal and no mention. BY-INSPECTION; reachability not shown.

## The claims

1. **Held.** `corner_holds` against my own dense oracle (exact angles by bisection): lines, arcs to whole circles, ellipses, polynomial and rational splines, reversed carriers, any plane and seat to 10 m, scale 1e-3 to 1e2, either normal, tilts near 0, 60, 120, 180°. About 5,600 to 5,900 decided corners at each of 1e-6, 1e-9 and 1e-12 (seed 11, effort 15): 0 wrong. On a ball and a shaft, 996 decided over the three bands: 0 wrong. 1 to 5% refuse on planes, about 10% on the curved faces, whose poses lean toward ties.
2. **Held**, by that and by argument: no three near pairs can go round. The 120° cut never matters (claim 14).
3. **Held** by reading and by the bodies under 9. The pinch passes `OneBound` in silence; by reading (no body run) a slit tip hides no crossing, since the other corner of the pair reads it.
4. **Not broken; read, not shown** (N2).
5. **Broken** for a reflex corner on one tangent (M1). Right elsewhere in what I ran.
6. **Cones held:** 5,072 cone cases right against my own cone, slants from 1e-4, both nappes, three bands, 0 wrong. **`walked_off` broken** by N1.
7. **Broken in amount, not in side**, by N1: the end's height is left out.
8. **Held** by derivation: chord angle at most κs/2, chord at least s(1 − (κs)²/24), and θ − x stays above 0.047 for θ ≥ 60°. The limit bends were not run numerically.
9. **Held on ordinary bodies.** 280 prism pairs with arc sides at a shared corner (six ops each), a cusp sweep, and splits by planes through and beside a corner, base against head:

   | ε | right on both | right, then refused | wrong volume |
   |---|---|---|---|
   | 1e-9 | 2,048 | 0 | 0 |
   | 1e-6 | 2,467 | 0 | 0 |
   | 1e-12 | 2,295 | 0 | 0 |

   Refused, then right: 453 at 1e-9, 526 at 1e-6, 513 at 1e-12. Most are splits the base refused as `SliverSector`. "Right" is the closed-form volume; it includes results that tier 3′ then leaves undecided, on either side.
   At 1e-9 and 1e-12 some of those splits now fail further on, in `Join(UnpairedLooseEnds)`, `Join(DegenerateSection)` or `Join(Euler(..))`, where they had a corner's name.
10. **Broken:** the list omits M2's, M3's and N4's. No answer from tangents in silence found. **Time:** the slowest whole corner was 1.0 s on a shaft (ellipses) and 0.55 s on a plane, unoptimised, four cores loaded. The body's 0.3 s is for one pair.
11. **Broken** in docs only (N5). I found nothing deleted that is still promised in code.
12. **Held where run:** at `Interval`, 1,009 answers on the ball and the shaft, none unlike `f64`'s. 9 corners refuse at `Interval` alone. The dual lane: not tested.
13. **Not broken.** I read the changed expectations in `sweep` and the roster; the osculating pinch at 1e-12 has a true reason in the body. Not every changed row in `topo` was read.
14. **My own faults** (the PR's four uncaught are matched by name, as I read them):
    - Caught by the PR's rows: the offset along the normal, the comeback check, the 24th in `apart` (planted with the floor's `along`), a cone's reach without its run, `sector_overlap`'s last rung.
    - Not caught: N2's, and `range`'s `ahead` check (`edge.rs:1338`), which my oracles do not catch either.
    - `beside-the-foot`: **a pose catches it.** `an_edge_that_climbs_is_never_answered_on_its_other_side`, a line climbing off the face against a circle in a leaning plane: 810 of 6,000 reads false with the guard out, 0 with it.
    - `over-not-at-foot`: **a pose catches it.** `an_edge_beside_another_up_a_steep_plane_is_not_over_it`, planes 65 to 85° off the face: with the guard out it answers `Over` 0.04 m beside the circle.
    - `corner-far-wide`: **cannot matter.** The vote in `most` is reached only with two near pairs, whose third then stands under 120°. `short` and the `Option` in `Turn::Far` are dead.
    - `walk-one-sided`: read as the `one_sided` in `clear` (:1563), **cannot matter**: an accepted piece is already within the zero on the side answered.
15. **Not contradicted.** The rows red here at 1e-9 are in the slow list. Not rerun: the fast suites, clippy, the PR's 34 mutants.

## Deviations

- Reported and filed: the kept straight tangent side, the three tangent readers, the wedge on the shaft, the crossing check. `decide_across_served` with no reader is noted on an open row that does not say it goes.
- Unreported: M3, N4, and M1's half-turn pieces against the module's own doc.

## What using it showed

`corner_holds` is easy to call right: three runs, a face, a band, and `Holds` makes the caller face each tie. Two rough edges. `Budget` covers "spent", "no wall bounds this" and "stands both ways", so M3 took a print to explain. And nothing outside the crate shows which pair of a corner refused.

## Rubric

- **Idiom and structure: 4.** One reading replaces five, and the types carry the ties; `by_wall` is long and hides an always-refusing arm.
- **Test quality: 3.** Strong oracles in `geom-brep`; the readers' own tables in `topo` are close to unheld (N2).
- **Doc and comment honesty: 3.** Limits are mostly stated with numbers; M3's "the rest read their side" and N5 are untrue.

## Keep from my branch

`review_a_corner_oracle.rs`: the three `corners_from_any_seat_*`, both guard poses, and `two_cuts_of_a_shaft_*` as M3's row. `review_a_departure_oracle.rs`: `a_dip_adds_*` and one band of the side oracle. `corners_of_a_curved_face_*` belongs in the slow set. From `review_a_corner_bodies.rs`, the cusp poses as M1's row and a few splits; the rest is a survey and takes 5 minutes.

## Style

Questions exercised: Q1 to Q7; Q8 only where noted. The four that matter most are starred.

- ★ `claim/edge.rs:1010,1061` (Q5, sure). One arm says an ellipse's plane "bounds no distance", and 50 lines on the same closure's error becomes `Budget`. A reader takes `Budget` for work spent; here no work could succeed. The class is `map_err(|_| Unread::Budget)`, which drops the reason.
- ★ `docs/predicate-dimension-audit.md:355` (Q4, sure). The PR edited a paragraph whose premise it had deleted. The class is a list updated inside text nobody reread.
- ★ `claim/corner.rs:98` and its module doc, "Near a half turn it says nothing" (Q2, sure). Doc, code and an `Option` argue a case that cannot reach an answer.
- ★ `topo/src/boolean/sectors.rs:2577-2580,2676`, `star/corner.rs:141` (Q3, sure). The table's `Over` and `OneBound` cells can change with no row noticing.
- `fate.rs:508-512` (Q4, sure). `bisector` argues from "the sector reader splits every corner a half-turn wide or wider", which M1 makes false.
- `sector_shape.rs:66` against `:734` (Q5, sure). The promise "each < 180°" and the cut that breaks it are in one file.
- `claim/edge.rs:1563` (Q2, likely). A decision that can only read Zero, defended by a comment. It may be wanted for the log; the comment does not say so.
- `boolean/sectors.rs:1733` `bound_run` and `star/corner.rs:100` `holds_direction` (Q1, likely). Both make a straight run from a direction and a length for the same reading, with different lengths.
- `edge_side_one_sided` and `curve_face_departure_one_sided` (Q1, likely). Two `one_sided` functions with one role in two modules, one refusing `Budget` and one `Unproved`.
- `boolean/sectors.rs:1747` `sector_holds` (Q1, likely). `within_signs` stays as a second reading and maps signs to `Holds` by hand; the doc says when, not why it is safe.
- `validate.rs:10685` `wedge_holds_named` with `WedgeNames` (Q1, sure). A table of names for one production caller, whose `straddle` "never records" but exists "because every `WedgeNames` carries one" (`rows.rs:607`).
- `sector_shape.rs` `close_shape` and `corner_shape` (Q1, likely). The spike's refusal is built by hand in each.
- `sweep/tests/a_closed_conic_in_the_partners_face.rs:1204,1635`, and two tracker notes (Q4, sure). They cite `geom_brep::claim::corner_holds` and `claim::edge_side`; the paths are `claim::corner::corner_holds` and `claim::edge::edge_side`.
- `carrier_distance.rs:1152` (Q2, unsure). "What steers the search decides nothing" stands over code whose steering picks the point that is decided.
- Lines edited and not re-wrapped (sure): `cover.rs:2546`, `sector_shape.rs:171`, `sectors.rs:2643`, `charged_read`'s doc, `rows.rs:607`, `edge.rs:811`. The class is a clause replaced inside a wrapped doc comment.
- `boolean/sectors.rs:5670` (Q8, unsure). `pair_search_generic_crossing`'s doc says "records carry transition codes" and leaves the reader to find which.
- Module docs (Q7, likely). In `edge.rs` 416 of 1,574 lines are comments, in `carrier_distance.rs` 478 of 1,473, and the bounds are derived in prose at each function. I would keep each derivation once, beside the row that checks it, and leave the promise at the function.

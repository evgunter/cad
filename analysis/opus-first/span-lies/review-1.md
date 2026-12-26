# Review of PR 11300 at `01cd27f895` — NOT-MERGEABLE-AS-IS

Compared with `21697ef9ad` (the merged-in main), built apart. The lying pose, the slit and the author's counts hold. But the head refuses operations that main builds, and one class is two plain convex-looking bodies at all three ε. Paths are under `crates/`; line numbers are the head's.

"Attributed by switch" means I built the head with one step at a time made switchable by an environment variable, and re-ran the same operation.

## Findings

**1. MAJOR, sure, DEMONSTRATED. A corner on a rim, beside the rim's tangent, is refused in every operation.** `topo/src/boolean/face_reading.rs:306` and `:504` (`past_an_end`).
- Pose: a cylinder r = 1, h = 1. A 0.2 × 0.2 × 0.3 block hangs under it with a corner at (1, 0, 0). One edge of its end face leaves the rim 10√ε off the rim's tangent, its long edge 0.1 off the axis; or 30√ε and 0.01.
- Main builds A∪B, B∪A, A∖B, B∖A at the right volume, and A∖B and B∖A pass tier 3′ in the poses I printed. The head refuses: `CurvedPierceUnsupported { trim: Some(Member) }`, on the PLANE bottom face.
- Width: on a grid of angles off the tangent and slopes, lost of the `A±B` that main builds: 10 of 44 at 1e-6, 12 of 64 at 1e-9, 10 of 80 at 1.37e-12. Wherever the wall's seam stands (checked at 1e-6 and 1e-9). Angles lost: about 1e-2 to 0.2 rad, 3e-4 to 3e-3, 1e-5 to 1e-4. A second family at 1e-6 (corner on the seam's foot, cylinder and bore) loses 144 of 1,908.
- Cause: the end's stretch is now read against the boundary for every end's meeting, and on main only for `OnSpan::Joined`. Here the end is the root itself. The rim runs beside the stretch, the pair's reading leaves it unread, and that refuses. Attributed by switch: without `past_an_end` it builds. Likely the basin meter's floor of `work/cpair/curve-pair-polish-meters-refuse-shallow-meetings.md` (by inspection), which says "No body door is known to reach the pose". One does now.
- Row: `a_block_cornered_on_a_rim_builds_beside_the_rims_tangent` on branch `splice/review-11300-rim-corner` (`1a72bc520c`). Red on the head at the three ε, green with that step off. Main builds its poses (run through my probe, not the row itself).

**2. MAJOR, sure, DEMONSTRATED. Operand orders that main builds are refused** (same function). Four random poses, an edge within the band of a bore, cylinder or cone:
- three refuse at `BoundSideRead::ChordSide` with a margin of 1.00001 to 1.004 zeros (one of the three at 1e-9 and 1.37e-12, two at 1.37e-12), one at a `geom::CarrierRead` at 1e-9;
- e.g. bore, 1e-9: main builds C∪W and C∖W and refuses W∪C and W∖C. The head builds the last two and refuses the first two;
- by switch: without `past_an_end` they build, and on two of them (a bore and a cylinder) the head's gains stay too;
- in some of these main's union has an in-band tier 3′. The differences are clean.

**3. MAJOR for the claim "none lost", MINOR in harm, sure, DEMONSTRATED. A slit that the measure or the finish cannot read refuses where main ships a body.** Attributed to `lying` by switch.
- Cylinder, bore: an edge in the wall that is no ruling, A∖B: `VolumeUncomputable { NotIsoRectangle { MeridianRead::Axial } }` (`geom-brep/src/props/curved.rs:2946`). The unit relaxed exactly this for the cone (`require_line_on_cone`) and not for the cylinder: the sibling was missed.
- Sphere: a short chord: `Pcurve … NoGeneralLane { Sphere, Line }`, 5 results; and `FaceThroughEdgeWedgeUndecided`, 3 results.
- In fairness: main's bodies mostly fail tier 3′ there (`FaceThroughEdgeWedge` on the cylinder) or are undecided, so a refusal is defensible for A∖B. But A∖B±C, whose main result is right and passes tier 3′, is lost with it. The body should say so.

**4. MINOR, sure, DEMONSTRATED. A body that the unit newly builds refuses its next operation, in one order, on a record's carry.** Cylinder less a V whose tip arc lies in the wall (the arc's slit), then a block whose top is at the arc's height: `(W∖B)∪C` is `CarryRefused { Carried(A), Unread { edge, face } }`, and `C∪(W∖B)` builds. Main refuses W∖B, so nothing is lost. It is still the last unit's shape. The same slit bodies also reach `ClassificationInvariant` ("a vertex is tied to two vertices bounding one face") in 12 to 14 results: a kernel fault on legal operands.

**5. MINOR, sure, DEMONSTRATED. `turns_back` is pinned by no row that I ran** (`slit.rs:3232`). With it always false, `boolean::slit` and seven sweep suites stay green at 1e-9, and six of them at 1e-6 and 1.37e-12. None of the about 7,500 results of mine that I compared moves. The one place I saw it act is a wedge over a flat floor, where it turns `EdgeInFace { Crossed }` into `CarryRefused { PartingReread }`. Claim 5 has no witness.

**6. MINOR, sure, DEMONSTRATED. Other mutants that survive the rows I ran** (topo's rows named for the module, and the sweep suites):
- `past_an_end`'s second end of a closed span;
- `slits`' "more than the twinned edges";
- `a_piece_held`'s fall-back to the record;
- the zero-length test in `run_in_curved_face`;
- `opposite()` in `validate.rs:12104`.
Also: with the whole of `past_an_end` off, 18 topo rows go red but no sweep row does, and the seam battery at 1e-9 reads the same. So no end-to-end row shows what the reading is for. My random battery does: 9 results are lost with it off.

**7. NOTE, sure.** C5's *Not yet* says certificates fail "near the least ε". On a torus they also fail at 1e-9 and 1e-6 in the last 3% of the band: 8 and 9 of about 1,560 spans, all 0.972 to 0.980 of the zero.

**8. NOTE, sure.** "At ε 1e-6 … 54 sweep rows … all pass": `a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it` is red at 1e-6 on the head. Main refuses the same way there, so it is main's red, unlisted.

**9. NOTE, sure.** `tesslie/a-slits-parted-end…` says all four poses mesh at 1e-9. Slit bodies in a further operation refuse `SelfTouchingTrimLoop` at 1e-9 as well: 11 of my 291 new results there.

**10. NOTE, unsure.** `conic_or_line_on` (`slit.rs:2356`) maps every refusal of the pose to `Off` for a line on a sphere or torus, an in-band one included. Main said `Off` always.

## Claims
1. **Held** at f64. 60,000 random spans (line, circle; five surfaces; closed spans; three ε): none that leaves the band reads `Lies`, though some have three points on. `Interval` and duals not probed. Skipping the certificate reddens 32 geom-brep rows.
2. **Held by reading.** The body does not list `curve_pair::on_surface::co_surface` and `carrier_distance::departure`. Both mean the span. The measure's cylinder arm is no reader of the pose but relies on the old meaning (finding 3).
3. **Held for silence, broken for cost**: findings 1 and 2. `Interval` only by the author's rows.
4. **Held for the bodies, with 3 and 4.** Straight, arc and ring edges on cylinder, cone and bore, seam on, beside and away, 11 bystanders, three and four solids, most orders: about 290 new results per ε, every volume right, tier 3′ clean or undecided, every mesh made closes. Rings refuse typed. My cone slits were few: its straight cases hit an older frontier.
5. **Not shown** (finding 5). No wrong answer seen.
6. **Held.** No record main reads was lost in a chain. Removing the certificate on the way, or `goes_in`, reddens rows.
7. **Held**, by reading the cases and by switch.
8. **Held.** Without the sort, about 12,500 results: no outcome changes, two refusals change their words.
9. **Held, with a remark.** The keel with a curved wall (bulge ±0.2) is not near tangent, yet uses the helper that excuses an undecided tier 3′.
10. **Partly**: findings 5 and 6.
11. **Broken as to "none lost"** (1 to 3). Held: no wrong volume, and the author's counts reproduce on this head: rim 6/1/3, seam 116/49/95, chains 0 lost, two bar sets per ε 0 lost. The `HELD` chains now gain 4,179/2,311/4,009 against this main (the body has 3,749/1,924/3,579).

## Deviations
- Silent: the row owes "no right result lost" (findings 1 to 3).
- Disclosed: the slit builds beyond the row's letter. An improvement, but it is what loses finding 3's results.

## Style (none blocks)
Exercised: Q1 to Q8.
- **Matters most. Q1, sure.** `slit::turns_back` writes `census.rs`' wall-beside-a-touch reading a second time (about `:6490`, the same `lean`, `back`, `r`, `steep/back` formula), and its doc says "as the census reads the same wall". The levers already differ: the census decides the lean from above and the parting from below. Two homes for one rule.
- **Matters most. Q4, sure.** The cone's measure was relaxed and the cylinder's not (finding 3). Look at the other `Premise::Inventory` gates that assume a line on a wall is a ruling.
- Q1, sure. `run_on_curved::cells` copies the clamp and hand-written sort of `line_runs.rs:199`, comment included.
- Q1, likely. `run_in_curved_face`/`goes_in` stand beside `run_in_plane_face`/`dives_in`: one rule, two walks, with the difference explained in prose.
- Q2/Q4, sure. `face_reading::on_the_run` is gone, but is cited in `face_reading.rs:16` and `reduce.rs:1816`, `:13970`. The first is a doc link.
- Q3, likely. `a_keel_with_a_wall_tangent…` drops the first wall's result (`let _ =`), so there only a wrong body can fail it. Several re-stated rows accept "builds or refuses typed".
- Q7, likely. `past_an_end` lets a member that cannot be read refuse even where the end is the root and the corner's own record exists. That order is finding 1.
- Q5, unsure. `lying_on`'s doc still names an arc, an ellipse or a ruling. Any line comes there now.

## Ratings
- Idiom and structure **3**: `lying` is one clear question at one place; two copied readings.
- Test quality **3**: strong rows for the pose, corners and census; `turns_back` unpinned, no end-to-end row for the stretch.
- Honesty of docs and comments **4**: counts reproduce, and what is not run is said; "0 lost" is true only of the author's batteries.

## Run
- Mine, both sides, three ε: slit chains (30,492 results per ε, and 14,616 with a fourth solid), random edges near walls (two seeds, about 57,000 per ε), corners on rims, touches (partial, 1e-9 only: no change against `419a6238219`), wedges over a flat floor.
- The author's rim, seam and chains at three ε, and bars (`60/3`, `15/99`).
- 21 switched mutants.
- Not run: full suites, slow sets, clippy, gates, demos, `editor-core`, Booleans at `Interval` or duals, cubic bars, the five families of ridges.
- Nothing was changed on the unit's branch or posted on GitHub.
- Started 02:24 UTC on 2026-12-26 (preparation; the frozen head from 02:46), ended 04:27.

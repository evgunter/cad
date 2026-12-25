# Review of PR 11121 (`266f793cb0c`): a face that is the rest of a closed surface

## Verdict: APPROVE-WITH-FIXES

The mend is right. I found no wrong answer from the region door on a torus, a sphere, a spindle's sheet or a spline closed both ways.

- **Fix before merge:** one red row (finding 1).
- **Fix in the same PR:** the unpinned spline (finding 3) and the note on the spline's second reading (finding 2).

"The question dropped" below means a local switch that turns the new comparison off. I made no worktree of the base, so "before" always means that switch.

## Findings

**1. MAJOR, DEMONSTRATED, sure. A fast-set row of `topo` is red.**
- The row is `pcurves::pole_slit_tests::a_sphere_patch_anywhere_in_latitude_reads_in_the_charts_region` (`crates/topo/src/pcurves/pole_slit_tests.rs:1229-1235`).
- It cuts a sphere along a patch and asks each of the two faces against itself, wanting `PositiveArea`. The far face now answers `RestOfSurface`.
- It is green with the question dropped. This is the same red that your lane reports.
- The loss is a second shape of what the body calls "two rests round one loop": one face against itself. The body does not name it.
- The row's doc says "overlaps itself with positive area" of both faces (`:1115`). That is now false for one of them.
- Hosted CI does not show it. On this head "gate ok" is green with every test job skipped.

**2. MINOR, DEMONSTRATED only with one constant changed, sure. On a spline closed both ways, the reading asked after the refusal still takes the rest for its hole.** At this head the pair is loud, but only because a work cap runs out.
- *The path.* `RestOfSurface` does not end the question, so `one_record_overlap` (`crates/topo/src/census.rs:10021`) goes on to the faces' own reading. For a spline that places points by ray parity (`contain.rs:1251`, then `spline_trim.rs`, `Trim::place`), and parity never reads the face's sense.
- *Why it is loud today.* On a chart closed both ways, `Trim::copies` needs more than its 9 copies and refuses every point.
- *What lifts it.* The open P2 row `work/sectarms/a-point-query-on-a-spline-chart-closed-both-ways-stops-on-its-work-cap.md` asks for exactly that cap to go.
- *Shown.* With the cap at 25, containment says `In` for a point in the hole and `Out` for three points in the rest. A rest against an opposed patch elsewhere then gives **no finding for the pair** in the census (`census.rs:10167`), though the two share an area.
- *A comment that is not true there.* `census.rs:10017` says that this reading's `false` "is a certificate on either path".
- *Also latent for a second reason.* Check 6 refuses a spline rest (`CurvedSenseInverted`), so no finished body gets this far.
- *Not a regression.* Before, the door itself said `Empty`.
- *Owed.* That P2 row should say that a rest has to be read there too, and this PR's closing text should not suggest that the spline is safe end to end.
- *To reproduce.* On my branch, replace the import `SHIFTS as COPIES` in `spline_trim.rs` with `const COPIES: usize = 25;`. Then run `RV_KIND=Spline RV_POSE=elsewhere <rv binary> b_census --nocapture`.

**3. MINOR, DEMONSTRATED, sure. The spline half of the rule is held by no row.**
- With a spline closed both ways taken for open, the PR's three rows, the gate's row and all 118 `chart_region::` rows stay green. My probe then finds 1,920 wrong readings.
- The gate's row has splines closed in one channel only (`closed_net`, `chart_region.rs`, `mod inf_arms`).
- The body can be built through public doors in about a page: a ring with an octagon's control polygon in both channels, its edges stated as iso-curves. It is in `crates/topo/tests/rv.rs` on my branch.

**4. MINOR, refusal DEMONSTRATED by the PR's own third row, wording BY-INSPECTION, likely. The user's sentence is false for a small patch with a hole.**
- Where the hole's edge is stored as the outer loop, the face refuses with "a face is the rest of a closed surface, round what its boundary bounds" (`validate.rs:5282`).
- That face is a washer, and it is what its boundary bounds.
- The variant's doc (`chart_region.rs:429`) and the module doc say the same. For a real rest the sentence is true, on a sphere as on a torus.

**5. NOTE, DEMONSTRATED, sure. The refusal can now depend on which face is named first.**
- A patch too thin to have a turn, against a wide rest, answers `Escalated` or `DegenerateLoop` one way round and `RestOfSurface` the other (all five kinds, ε = 1e-6).
- `Escalated` stops `one_record_overlap`, and `RestOfSurface` lets it go on. So for an in-band patch the census could refuse in one order and answer in the other. That step is by reading; I did not build it.
- Every answer I saw was still sound.

**6. NOTE, BY-INSPECTION, likely. Nothing open tracks the reading that is owed.** The refusal ends in `NOT_YET_ENDING` and the P1 row closes. I searched `work/` for "RestOfSurface" and "rest of a torus/closed" and found no open row for reading the rest with its polygon as a hole.

**7. NOTE, DEMONSTRATED, sure. On a sphere or a spindle's sheet, the rest that tier 3 passes never reaches the question.**
- With its poles or apexes on struts from the loop, tier 3 had nothing but `ScaffoldAtRest` to say of it.
- The door refuses that body `ArmUnbounded` first, under both senses, as it did before.
- So the PR takes nothing from such a body, and its sphere rows hold bodies that tier 3 refuses. I did not try poles as lone-vertex rings.

## Claims

**1. A turn against the sense is a rest, and nothing else is: held.**
- 300 random pairs for each kind (torus, sphere, spindle sheets of both signs, spline closed both ways), random senses, four pairings of patch and rest, three bands, both orders: 0 wrong readings. On the analytic kinds the loops start anywhere in the turn, so many cross the seam.
- With the question dropped, the same draws give 9,234 wrong readings.
- Mirrored bodies read alike.
- A loop with a corner at a pole refuses `ArmUnbounded` or `LoopWinds`, never `RestOfSurface`.

**2. No surface is missed and none is asked in vain: held, one part by reasoning.**
- A spline closed one way with a point at both ends refuses `ArmUnbounded` in every pair, as `seam_gate`'s comment says.
- A point at one end only was not built. The least stretch is zero there too.
- Asking wherever one channel closes turns the gate's row red, on the cylinder.
- A spline whose closure is undecided counts as closed, which is the safe side.

**3. Rings, each storage: held.** 120 random faces for each of the five kinds, both storages, three bands: 0 wrong. Hole stored as outer: `RestOfSurface`, or an earlier refusal. The other way round: right, or a refusal.

**4. What it takes away: finding 1, and otherwise nothing in the fast sets.** I counted the pairs that get past the seam gate, on 6,710 fast rows of `topo` and 3,155 of `sweep`:

| set | pairs on a closed surface | refused `RestOfSurface` |
| --- | --- | --- |
| `topo`, without the PR's own rows | 3 | 1, the row of finding 1 |
| `sweep` | 0 | 0 |

- Pairs refused at the gate or before it are not in these counts.
- `sweep`'s fast set passes whole.
- I built no notched donut in its mould, ball with a flat, or O-ring in a groove, and moved or edited none. That part is not settled beyond the counts.

**5. A thin loop refuses first: held at 1e-6; not settled by a run at 1e-9 and 1.37e-12.** My thinnest loops are far above those two bands. By reading, the turn is decided before the sense at any band. For the pair as a whole, see finding 5.

**6. The readers of the refusal: arms held, sentence see finding 4.** Every match that has `LoopWinds` has the new arm: `confirm_only.rs:255`, `finish.rs:2429`, `validate.rs:5282`, `chart_region.rs:578` and `:646`, `test_support_samples.rs:236`, `census_g2_carrier.rs:454`.

**7. The sense against the chart's normal: held, by inspection and the counts.**
- Only planes and cylinders are ever carried into another face's chart, and neither is asked. On a closed surface both faces are read in one chart, each from its own rows, so each face's own sense is the one asked.
- The restriction matters: in `topo`'s fast set about 1,100 plane pairs and 160 cylinder pairs have a loop that runs against its own sense in the chart it is read in.

**8. Callers that meet the refusal:**

| caller | what `RestOfSurface` becomes |
| --- | --- |
| `sweep_conformal_patches`, `census.rs:10112` | the faces' own reading is asked next; see below |
| `confirm_patch`, `:17683` | a finding, loud |
| `pair_verified` and its either-order form, `:2246` | "not verified", then the confirm pass reports it |
| the planar arms, which drop some refusals | never reached: planes only |

Census of a rest against an opposed patch on one record, for torus, sphere and spindle:

| patch | truth | question dropped | now |
| --- | --- | --- | --- |
| elsewhere | share | **no finding** | `CensusUnsupported` |
| inside the hole | apart | `UnrecordedContact`, false | no finding, right |
| across the edge | share | `UnrecordedContact` | `CensusUnsupported` |

So no caller turns it into a wrong silent pass at this head. The spline does once its cap is lifted (finding 2).

**9. The two gaps.** The missing count should not hold the merge: it is above. The spline row should go in with the fix for finding 1, since a mutant survives without it and the body is easy to build.

**The body's other statements.** "Red with the question taken out: all three rows" holds. A sphere taken for open turns two rows and the gate's row red; a spindle's sheet taken for open turns only the gate's row red. Check 6 refuses a plain cut's rest on all five kinds under both senses, not only on a torus.

## Style

The first three matter most.

1. **Q1, most important, sure.** `chart_region.rs:3658` writes out `ran_ccw != (sense == ALONG)`. `crates/geom-brep/src/polygon_orientation.rs:1` calls itself "the one statement of the rule, for a reader that holds a face's `sense` bit and a polygon in its chart", and the mesher uses it. `cover::is_bounded_side` (`cover.rs:2053`) asks the same question of the same loop for the face's window. An earlier closed row (`work/embedwalk/the-torus-face-cover-takes-its-loops-rectangle-...`) was this same mistake in another reader, so this is a class that keeps being met one reader at a time.
2. **Q4 and Q1, important, sure. Other readers that forget the sense.** Two take a spline face's polygon for the face: `Trim::place` (finding 2) and the mesher's spline arm, whose doc says that it takes the polygon's orientation "unchecked" (`crates/mesh/src/trimmed.rs:3361`). On a rest, that arm would mesh the hole. Other users of the trim are `none_within` and `farthest_inside` (`spline_region.rs`), the ray test in `solid_contain.rs`, and `boolean/slit.rs`.
   - *Where I looked:* the containment door, `cover`, the row of tests in `boxes`, and the mesher's orientation read the side properly on analytic kinds.
   - *Only searched, not read:* `props`' trimmed quadrature, `sphere_region_cover` and `injective`.
3. **Q1, important, sure.** "Closed surface" now has two meanings under one name. `geom_brep::props::closed_surface` (`curved.rs:2856`) lists a sphere, a torus and a spindle's sheet, and refuses a spline. `seam_gate`'s local list has the same three and adds the spline. The list is also written in prose in the module doc, in `seam_gate`'s doc and in the row's doc.
4. **Q7, likely.** `seam_gate` is a gate that now also answers whether the surface is closed, because it had the periods at hand. The answer travels as a bare `bool` through `ScaledFace::build`, whose two arms were folded into a tuple to make room. A reader of `build` cannot see where the fact comes from.
5. **Q3, sure.** The rows' `read()` compares only `is_ok()` between the two orders (`the_rest_of_a_closed_surface_is_no_chart_region.rs:210`), so it cannot see finding 5. The ringed case asserts only what the answer is not (`:300`), so a door that refused every ringed face would pass it.
6. **Q3, likely.** The gate's row decides what it expects by a list of names, `["sphere", "spindle", "torus"]` (`chart_region.rs:6802`), beside a table that already holds each kind's channels. A kind added to the table expects "open" without anyone saying so, which is how the spline went unasked.
7. **Q5, likely.** `RestOfSurface` names one shape, and the test it stands for is "the stored outer loop's polygon is what the face leaves out", which a washer meets too. The name, the variant's doc and the user's sentence all inherit that.
8. **Q2, unsure.** `ScaledFace::build`'s doc spends nine lines on one comparison. "On an open surface the other side has no end, so no face is it" (`:3611`) is the premise for not asking, and nothing enforces it there. `cover.rs:2042` speaks of a cylinder wall on its loop's unbounded side. Today `LoopWinds` refuses such a wall for its rims.

## What I ran, and what I did not

**Ran:**
- the PR's three rows and the gate's row, with seven mutants;
- `topo`'s fast set (6,708 of 6,710 pass: the row of finding 1, and one that objects to my unlisted probe file);
- `sweep`'s fast set (3,155 of 3,155);
- my probes, which are on `scalar/review-the-rest-of-a-closed-surface` at `8b7432db3a8` (`crates/topo/tests/rv.rs`, with a `[[test]]` stanza; not for main).

The fast sets and mutants ran on a tree that also held my switches and counter, all reverted since.

**Stopped early:** 211 slow rows of `topo` picked by name. 121 had started: 114 passed, 3 were cut off by my stop, 4 failed.
- `chart_region::from_computed_rows::the_interior_witness_enters_as_computed` pins a count of decisions that my counter raises. I did not run it clean.
- Three `chord_join::torus_ring_rows::*_winds_its_island_as_the_oracle_does` rows pin counts and read fewer than they want. The PR touches nothing there, but I did not run them without it, so they are **not attributed**.
- None of the slow rows that ran reached a closed surface at the gate.

**Not run:** the review's own table of 1,200 pairs (your lane's comment on the PR has it; my probe is a separate draw), the full suites at 1e-6 and 1.37e-12, `sweep`'s slow set, clippy, the gates, the doc gate, and anything on the base.

## Deviations judged

- **Refusing the rest instead of reading it:** right for now. It owes an open row (finding 6).
- **Two rests round one loop refuse:** acceptable and disclosed. A face against itself is not disclosed (finding 1).
- **No spline row:** disclosed and not scheduled. It should not stay so (finding 3).

My target directory is deleted, no job of mine is running, and the worktree `/root/.local/share/cad-work/scalar-rev-rest` stands at my probe commit.

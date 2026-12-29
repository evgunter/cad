# Review of PR 11327 at c9febfc92a

**Verdict: APPROVE-WITH-FIXES.** Where it builds, it builds `fillet(p) ⊔ q`, and I found no wrong body, no dropped record and no overlap said twice. But the family of refusals that it says is closed is still open at the trimline, from the inside. Either the code covers that, or the *Not yet* and an open row come back.

**How I tested.** A scene runner through the document API builds the blend of `p ⊔ q` and `blend(p) ⊔ q`, and compares solids, shells, volume, each record by the coordinates of its cells, overlaps and undecided pairs. The base is the merge tree of fbecaccb7a and f8437799d7, built separately.
- About 80 hand-written scenes, most with both verbs. Some ran at f64 only.
- 192 random chamfer scenes on a grid that often lands on trimlines (L edge, step, concave plus convex request, concave three-edge nook, cube corners of two and three bands), f64. 181 are identical to the oracle, 9 refuse (all MAJOR 1), 2 have one extra unread pair (NOTE 1).
- 160 random Boolean, split and shell scenes, head against base.
- 15 planted faults.

Chamfers are the exact oracle. With a round, the census often leaves the oracle side undecided, so its records are missing there and a record comparison says little.

## Findings

**MAJOR 1. A rest that ends exactly at the trimline from the inside still refuses the blend.** DEMONSTRATED, sure.
`crates/topo/src/boolean/records.rs`, `landings`; `crates/sweep/src/blend/strips.rs`.
- L edge at (1,1) blended at 0.5, block on the wall over y 1.1..1.5: `ContactCarry { Unread { record: 0, cells: [support, rest] } }`. The same block ending at 1.49 builds and matches the oracle.
- The same for take-offs: a bar's top edge at 0.2 under a block over y 0.3..0.45 or 0.3..0.8, and a block whose corner point is on the trimline.
- The same at two- and three-band corners, in the nook, and in a mixed request.
- An edge touch whose end is at the cut of a side edge refuses `Stale { record: 1 }` (cube edge blended at 0.2, a wedge's edge along x=1, y=0 from z 0.8).
- One such piece refuses the whole operation, though another piece rests properly.
- Fillet and chamfer alike. Of these, the bar's corner-point scene and the side-edge scene (chamfer), and one cube corner, were also run at Interval and at eps 1e-6 and 1e-12, with the same refusals. Base refuses the hand-written scenes in the same words, so it is no regression.
- By inspection, likely: what is left of the support meets the rest along a line only, the confirm of that pair cannot read it, and `landings` returns `Unread` before it asks the removed part, which holds the touch. "A removed part that holds the touch settles it, whatever another leaves unread" was given to removed parts only, not to a kept piece that does not read.
- The rows try "up to the fill's edge" only from outside (y 1.5..1.8). A block as deep as the fillet's size is an ordinary dimension.

**MAJOR 2. A piece with an edge on the trimline that leans into a chamfer's added material refuses the blend.** DEMONSTRATED, sure.
L as above, chamfer 0.5, triangle (1,1.5) (1.02,1.2) (1.2,1.3), z 0.25..0.75: `NotFinished { CoincidentWedgesOverlap }`. The oracle builds. Also a triangle across the fill, and a rod of radius 0.8 tangent to the wall at the trimline. The fillet of the same scenes builds. Base refused the three I ran there or the same class (rod, and one triangle).
The rule says added material in another piece is a finding and never a refusal. The new sentence at `crates/sweep/README.md:494`, "A touch up to the trimline shares no volume with `F`. It stays, and is no overlap", is false for these pieces. The row "an edge on the fill's edge" uses only a triangle that leans away.

**MAJOR 3. The docs and the tracker say that this is done.** Follows from 1 and 2, sure.
`docs/DESIGN.md` and `crates/sweep/README.md` lose the *Not yet* "a blend refuses where another piece rests on the blended one within its fill", and `work/bypiece/a-blend-refuses-where-another-piece-rests-on-the-host-within-the-fill.md` is closed. The PR body says "builds under a piece resting there" with no exception. If 1 and 2 are fixed here this goes away. Otherwise keep a narrowed *Not yet* with a row.

**MINOR 1. The naming of a cap's cut-off corner has no effect that I could find, and the work/band row credits it with the fix.** DEMONSTRATED, sure for the scenes run.
`strips.rs`, `Strips::cut_off` and the arm of `hold` with no crease.
- With that arm switched off, all five rows I ran in `ops_over_an_overlapping_assemble` pass, and nine cap scenes with both verbs print identical output.
- Base already builds all nine, including the pose of the row "on the end's corner". The carry takes a cap as moved whole, so a touch lost with its corner is already consumed.
- So "Done for the plane–plane band: the corner … is named removed (`Strips::hold`)" in `a-blends-shrunk-cap-and-end-faces-…` gives the wrong cause, and those two poses cannot go red for it. Making `cut_off` always true does turn a row red, so today the arm can only do harm. Delete it, or show a scene that needs it.

**MINOR 2. `on_removed` drops what it cannot read.** BY-INSPECTION, likely.
`records.rs:723`. An `Err` from `touched` is skipped ("A member that does not read is not found"). Where the record lands on what is left while the covered strip does not read, the certain overlap is not said here, and only the reach reading is left to say it undecided. The rule is "said undecided, never left silent". I found no scene where both are silent. `Strips::shape` makes unread members on purpose.

**MINOR 3. Some conditions have no row that can catch them.** DEMONSTRATED, sure that the rows I ran miss them.

| Planted fault | Caught by |
|---|---|
| any touch counts as a rest | sweep, line touch |
| only one stored surface counts | topo, minted cell |
| any body holding the key is read | topo, removed member |
| side-edge spans not named | sweep |
| overlap said twice | sweep |
| an existing undecided entry is not replaced | editor-core, foot |
| `covered` never asked | editor-core, foot |
| `shape` does nothing | editor-core, foot |
| other cell read alone, without its pieces | editor-core, take-off |
| `cut_off` always true | editor-core, fill |
| corner never named | nothing |
| `bounds(..)` dropped | nothing |
| "not both minted" dropped | nothing |
| "same side" dropped | nothing |
| `begin` only at the first carve | nothing |

Rows run: `one_record_carry`, `vertex_on_edge_records`, `blend_carries_records`, and five in `ops_over_an_overlapping_assemble`. The last four faults also changed nothing in 20 more scenes (two rims in one request, a rim and a foot, nook, cube). They may be equivalent. If so, the conditions want deleting or a reason.

**MINOR 4. The hosted gate tested nothing, and the body's figures are the author's own runs.** Sure.
At c9febfc92a `gate_ok` is a success while the test, slow set, interval and lint jobs are all skipped. The body does say the mutant result is still to come. I did not repeat the suites, so 531 of 532 and 1250 of 1254 are unconfirmed. Each of the four named reds does have a row on GREEN.

**NOTE 1.** Beside a round band the blend also reports 2 to 12 `CensusUndecidable` pairs, or an `UnrecordedContact`, where `fillet(p) ⊔ q` says only the overlap. A scene with no touch at all does the same, so it is older than this unit. The rows' `told_of` counts only `AddedUndecided`, so an expected `(1, 0)` does not show them.

**NOTE 2.** Where the `⊔` left a touch unrecorded because another pair was undecided (a rod tangent to the wall), the carry has nothing to carry, so the blend holds fewer records than `fillet(p) ⊔ q`. The touch is said at the `⊔`. In the scene of a rod standing in the corner and tangent to the wall, the overlap is said undecided where the oracle is certain.

## Claims
1. **Falsified** at the trimline (MAJOR 1, 2). Held elsewhere in what I ran: both verbs, two- and three-band corners, caps, side edges, both supports, several pieces, stacked pieces, closed rims, a post's foot.
2. **Held** in every scene with an exact oracle, area plus line on one face included. Not tested: a pin in a bore, cone and sphere seats, a rest with a hole in one face.
3. **Held.** 160 scenes print the same on head and base. 8 refuse on both and 9 were bad scenes of mine; most of the rest carry records.
4. **Held** in what I ran, but it is half the rule that is needed (MAJOR 1).
5. **Held.** No false overlap: a small rod tangent at the trimline under a fillet, wedges leaning away and pieces at the band's end say none. None was said twice.
6. **Partly held.** Strips and side edges are read rightly, two rims in one request included. The cap part does nothing (MINOR 1). An operand with no record keeps no body, by inspection.
7. **Not tested** by a run of mine.
8. **Held.** 22 chamfer scenes at 1e-6 and 1e-12, each at f64 and Interval, answer alike, refusals included, and the hand scenes that I ran at Interval agree with f64.
9. **Mostly held.** The changed expectations look right by reading. See MINOR 1 and 3 for rows that cannot catch what they name.
10. **Falsified** (MAJOR 2, 3).
11. **Held** by inspection: no second reading of a rest, of point-in-face or of the reach. See Style for a small copy.

## Using it
The scope is right, and what a user sees where it builds is what the rule promises. The weak spot is equal dimensions: a block as deep as the fillet is drawn often, and the user gets `Unread` with two face keys, which does not say that moving the block by a hair would build.

## Style
Questions exercised: Q1 to Q7. Q8 only for `records.rs` and `strips.rs`.
- **(matters most) Q7, sure.** `strips.rs`, `hold`: a strip is recognised by "a face not there before, across an edge from one on the same surface", then sorted by crease or by `cut_off`. The carve that cut it knows what it is. `cut_off` is a guess about signs made to correct that inference.
- **(matters) Q3, sure.** `ops_over_an_overlapping_assemble.rs:2079`: `if after.is_empty()` skips Interval for three of the four poses, and only the doc's "Under the fill whole, at f64 and at Interval" hints at it. I ran two like them at Interval and they agree with f64, so the condition can go or be explained.
- **Q3, sure.** Same file, line 1931: records are left out by matching words in the scene's label (`what.contains("on the top")`). Renaming a scene changes what is asserted. A column would do. The same file already does this with `what == "both blended"`.
- **Q7, likely.** `Strips` depends on call order: `begin`, `hold`, `shape`, then `bodies`. Nothing enforces it, and leaving out a `begin` is caught by no row. `spans: usize` is a cursor into another struct's vector.
- **Q5, sure.** `naming.rs`: `spans` says "Named only where the operand has a record to carry", but `split_fragment` always pushes and a `retain` in `surgery.rs` trims later. The sentence is true only of the finished value.
- **Q5, likely.** `BlendNaming::strips` and `spans` are public and hold keys of bodies that no caller can get.
- **Q4, sure.** `lineage.rs`, `Division::removed` still speaks of "the body the carry reads them in", one body, where a carry can now have several.
- **Q2, sure.** `strips.rs:2` cites "`docs/DESIGN.md`, D1", which DESIGN's own table lists as old numbering for [topology]. The clause meant is [topology.records]. `records.rs` has the same habit.
- **Q1, likely.** `strips.rs:187` `edges_of` walks a face's loops again, beside `sweep::test_support::rims::face_edges` and topo's private `FaceView::edges`. Worth a look for others.
- **Q7, unsure.** `on_one_surface` says two planes rest over an area, though two coplanar faces can meet along a line alone, which is MAJOR 1's geometry. Today the confirm refuses that pair first, so a fix of MAJOR 1 should look here.
- **Q7, unsure.** `surgery.rs` reads removed members twice, once in the carry and once in `on_removed`. The carry could hand back what it found.

## Ratings
- Idiom and structure: **3**. The carry's part is clean and general, but `Strips` infers what the carve knows and has an arm with no visible effect.
- Test quality: **3**. The oracle rows are good and 10 of 15 faults are caught, but the inside of the trimline was not tried and two cap poses pass without the change.
- Honesty of docs and comments: **3**. Limits and reds are mostly stated, but a *Not yet* went that is still true and one row credits the wrong mechanism.

## Branch, and what I did not get to
Branch `bypiece/review-11327-k7qz3`, commit eeba196fa15511c245113a93b7bb4ff1ac2fd9fd. `crates/editor-core/review-11327/README.md` says how to run the scenes, the generators and the planted faults. The probe prints differences and asserts nothing, so it is not yet a test for the suite.

Not reached: the ruled band with an arc profile, chains of ruled links, curved seats, a solid touching itself, random scenes at Interval, the viewer and the Python suite. I took about 35 minutes of the two hours. I read no other reviewer's branch or notes.

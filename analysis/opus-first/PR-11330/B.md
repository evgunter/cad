Review of PR 11330 at ec8cbea111 (base fbecaccb7a)

## Verdict: APPROVE-WITH-FIXES

I found no silent overlap, no false overlap, no draft refused because of another piece, and no lost or invented record beside flat pieces. Fix before merge: F1 (one overlap said twice) and F2 (claim 6 has no test that can fail). F3 needs a decision or a tracker row. F4 is a cost regression that wants a row.

**What the verdict rests on.** This is a draft PR. At this head every hosted test, lint and build job reads `skipped`; only `change filter`, `merge ref` and `gate ok` ran. So the suite numbers in the body are the author's local runs, and nothing hosted confirms them. I re-ran only `draft_beside`, `draft_plane_walls` and `draft_fuzz` (56 of 56 green) and the two new editor-core draft rows (green). The last commit changes only the slow set and the tracker row, as the body says. `work.py lint` is ok.

## Findings

**MAJOR**: none.

**MINOR**

**F1. One overlap is said twice when both pieces are drafted in one request.** `draft/added.rs`, `added_material` (the loop over `solid` and `other`). DEMONSTRATED, sure.
- The block's wall and a box's wall, 1.5 apart, both lean out by z/2. `made.overlaps` holds (0,1) and (1,0), at f64 and at Interval.
- In a document (the L and a piece 0.6 away, both leaning 0.45): neither wall alone says anything. Both walls in one request give **2** interference findings, at both scalars. The same two drafts one after the other give **1**.
- The shared lump is a single region, made only of material that both drafts added. This falsifies "none twice" in claim 3, and `MadeRead::overlaps` ("each once").
- `two_solids_drafted_together_are_read_where_they_end` cannot see it: it compares `said()`, which drops the count. A mutant that reads each pair in one direction only also survives every draft row and three document draft rows.
- A plain one-direction loop is not obviously right: A's new material in B's old material, and B's new in A's old, can be two different lumps.

**F2. Nothing pins "within one solid nothing changed" for touches.** `draft.rs`, `untouched_records`. DEMONSTRATED by mutants, sure.
- The only kernel rows that reached `RecordedTouch` and `SharedPoint` used two solids. This PR turned them into rows that expect success.
- Three mutants each leave all 52 non-random draft rows green: the whole function returning `Ok`; only the record check removed; only the shared-point check removed.
- Other uses of the two variants in the tree are hand-built values in `refusal_concision_chains.rs`, and tag mappings.
- The behaviour itself is right today. A pocket and a void that meet corner to corner in one block refuse `RecordedTouch`, in the same words as on the base. That scene (`touch_within_one_solid` on my branch) would serve as the row. I did not reach `SharedPoint` with a one-solid body.

**F3. Walls of two solids on one surface record still turn as one wall.** `draft.rs`, `selection` and `turned`. DEMONSTRATED, sure. The code is unchanged from the base, but the new header text now contradicts it.
- A block cut through by a slot (z 0.9 to 1.1) is two solids whose x=4 walls share a record. With the neutral plane at z=1, in the slot, drafting both walls builds.
- The same two solids made as two boxes refuse `PivotMissesWall`, as each half alone does. Planes at z=0, 0.5 and 1.5 show the same split.
- So `draft(p ⊔ q)` serves what `draft(p)` refuses, and the answer depends on how the operand was made. The new header says "each question above is asked within one solid"; the pivot question is not. I found no case the other way round (refused together, served alone).

**F4. A clear neighbour round a part with many drafted walls is expensive.** `added.rs`, `Pair::found` and `Pair::part`. DEMONSTRATED, sure of the ratio. A gear with every flank drafted, in a flat cavity that clears it, unoptimised build:

| drafted walls | base, alone | base, in cavity | head, alone | head, in cavity | cells read |
|---|---|---|---|---|---|
| 64 | 0.35 s | 0.57 s | 0.41 s | 3.8 s | 489 |
| 160 | 1.8 s | 2.7 s | 1.8 s | 33 s | 1745 |

- That is about 7 and 12 times the base. The answers stay right, and the 8192-cell cap was not near.
- The likely reason, by inspection: the box is parted by all of the solid's own changed faces before the other solid's faces are asked. (Likely, not profiled.)

**NOTE**

**F5. A decided round touch loses its record though nothing at it moved.** `carried_records`. DEMONSTRATED, sure. A `union` records a ball resting on the block's cap. Drafting the far x=4 wall by 0.1, either way, drops the record, and two undecided pairs replace it. It matches the letter of claim 5, and the base refused. But a user sees a known touch become unknown because another edge of that face moved. The body mentions only the round pin that was undecided already.

**F6. Several guards in `added.rs` have no row that fails without them.** DEMONSTRATED, sure for the rows I ran. These mutants survive `draft_beside` (random row included), `draft_plane_walls` and `draft_fuzz`:
- a place on the skin always read as clear (the `off` guard removed), and the `off` guard loosened;
- `Adds::Unread` read as `No`;
- a solid whose faces do not select read as clear;
- a curved face whose vertex does not read skipped;
- `reached` always the other solid's first face.

The first five protect "never silent"; the last picks the face the finding names. Some may be unreachable, in which case the code is more than the question needs.

**F7. The renumbering in `carried_through_only` is unpinned.** Citing the filtered place in place of the original survives the 52 non-random kernel rows and three document draft rows. DEMONSTRATED, sure. A wrong citation would name the wrong coincidence.

**F8. `crates/topo/README.md` still says that "a split and a shell" decide between solids by made cells, and that "these two doors only take material away".** The draft now does the same and adds material. BY-INSPECTION, likely. The blend may already have made this stale on the base.

## Claims

1. **Held, but for F3.**
   - 805 served random drafts of concave outlines with pockets, holes and voids, tilted pulls and neutral planes, beside 1 to 3 turned pieces: volumes and record counts equal `draft(p) ⊔ q`. No draft was refused beside a piece and served alone. Refusals agreed, but for one draw where my own picker chose a wall twice.
   - Two and three drafted walls at a corner, a piece swallowed whole, and a piece that holds the wedge are right.
2. **Held.**
   - My oracle for flat pieces was the volume of (after − before) ∩ q by Booleans: about 1,620 pairs in the random scenes and over 1,890 in the grid scenes, with no silent overlap. 15 pairs in the random scenes had no answer because the Boolean refused.
   - Round pieces (balls, cylinders, tubes, half balls, turned): 271 drafts at the default ε against sampled places, none silent.
   - Corner posts, a 1e-7 cube, a 1e-4 plate on the old wall, and angles of 1e-5 and 1e-7 are all said.
   - Far out: decided right to 1e-6 at 100 m and 900 m. The 5000 m scene printed no result, so it is untested.
3. **First two parts held, "none twice" falsified (F1).** No flat pair was undecided and no false overlap was said. Of the 271 round drafts one was undecided. In three, "overlap" was said where 61,500 random places found none; all are thin tubes or rods, and the code says it only from a point it certified in both, so I take them as true.
4. **Held.** Where the draft makes an old overlap larger, the draft says one new pair. The PR's own row pins that a user then sees two findings, the assembly's and the draft's. That fits the rule: the second is about the added material. A third draft elsewhere says nothing again.
5. **Held to the letter; see F5.** On the grid scenes (faces, edges and corners falling on each other) the record sets equal those of `draft(p) ⊔ q` exactly, cell by cell, in all 434 at the default ε. An unrelated touching pair changes nothing.
6. **Held in behaviour, unpinned by tests (F2).** 300 random one-solid drafts give the base's volumes, refusal values and refusal texts, character for character.
7. **Held for the straight concave edge.** 300 fillets and chamfers of the L beside turned flat pieces, some with holes, are identical to the base, 145 of them overlapping. Curved supports and curved neighbours are not tested. I found no second copy of the flat reading. On the size of `added.rs`, see F6 and Style.
8. **Held.** Grid scenes agree in pairs, records and unread counts at Interval, in 105 draws at the default ε and about 125 more at 1e-6, 1e-8 and 1e-11. Grid, random and a few round draws at 1e-7 showed nothing wrong.
9. **Held for separate pieces, falsified by F4.** Medians, head against base, optimised build: one solid 2.3 to 2.4 ms against 2.2; 18 pockets 50 to 51 ms against 49; 60 other pieces 99 to 100 ms against 100; 150 others 256 to 260 ms against 249 to 252.
10. **Partly held.** The changed expectations are right. The removed wall-reaches-another-solid rows are covered by `draft_beside`. The refusal rows for touches are not replaced (F2). I did not re-plant the author's four mutants. Of my 16, 11 survive and 5 are caught (old-shape faces only; curved undecided read as clear; a low cap made silent; the wrong wall named; thin cells dropped).
11. **Mostly held.** `docs/DESIGN.md` lost only the *Not yet* that is done, and the DRAFT-DESIGN row is right. Exceptions: the header sentence in F3, and F8.

## What using it showed

- The scope is right. Leaning a wall into a neighbour now builds, and says so at the draft, where a user would look.
- Round hardware is noisy. Each draft that re-trims a cap with a round pin on it hands back 7 unread pairs, though nothing near the pin moved. A plate with several pins would bury a real overlap. The body states the limit but not the count.
- Drafting two mating parts in one request is the natural use, and it is the one that says its overlap twice (F1).

## Style

Questions exercised: Q1 to Q8. The first three matter most.

- **Q3, sure.** `draft_beside.rs`, end of the random row: `assert_eq!(unread.is_empty(), kind != 3 || unread.is_empty())` is always true for a ball. For the other kinds it means "unread is empty", which it does not say.
- **Q1, sure.** `draft_beside.rs:44-116` has its own `block`, `boxed`, `less`, `facing` and `from_level`, which `draft_plane_walls.rs` has too. The two `facing` differ in what they return. This is a class: I would look at the other suites that build a block and pick faces by normal.
- **Q7, likely.** `Pair::part` (`added.rs`) is about 130 lines with six closures, and its order of early returns carries the soundness argument. `Adds` has four answers and `SolidContainment` three, and which combinations are possible is left to the reader. F6 is what that looks like from outside.
- **Q1, likely.** `added.rs` `place` and `middle` do the job of `box_corner` and `middle` in `blend/reach`. `ALONG` is a constant of the same name and role in both, with different values. `places_of` and the blend's `point_within` are two hand-made lists of places to look at. The flat reading got one home; the search for a place in both did not.
- **Q5, sure.** `tests/common/beside.rs` says it is "What a blend says" throughout, and the draft now uses it.
- **Q5, likely.** The `flat_region.rs` header speaks of "the tube", while the type holds any number of hollows, balls included, and `no_deeper` gives up its second reading past one hollow. That limit is only in the code.
- **Q2, likely.** The `added.rs` header argues at length that a cell is whole once no face enters it. The code relies on it in the `off` branch, where no assertion or row checks it (F6).
- **Q7, unsure.** `carried_through_only` takes places, clones the rows, carries them, then renumbers both refusals and citations. A filter inside the carry might need no renumbering.
- **Q3, likely.** `a_point_that_two_solids_share_parts` checks only a volume that the draft leaves equal by symmetry, so it would pass if the corner did not part.
- **Q8, unsure.** `MadeCells::of` is computed twice for each draft of an assembly, in `carried_records` and in `Made::of`. For one solid the first is computed with nothing to read.
- **Q6, sure.** The deviation for small dips into curved pieces is disclosed and has a row. The lost round record (F5) and the cost (claim 9 says it was not measured) have none.

## Ratings

- Idiom and structure: **4**. Self-interference is scoped to one solid by small edits, and the flat reading has one home; `Pair::part` is dense.
- Test quality: **3**. The random row against a closed form is strong, but 11 of my 16 mutants survive and the one-solid refusals lost their only rows.
- Honesty of docs and comments: **4**. The body lists its gaps plainly; the header sentence in F3 is not true of the pivot, and "each once" is not true (F1).

## Branch, and what I did not get to

Branch `bypiece/review-11330-xxxx`, commit (commit). The probes are in `crates/sweep/tests/review/` (with `mutants.patch`), and one document probe is at the end of `ops_over_an_overlapping_assemble.rs`. They print and mostly do not assert, so they are not ready to join the suite as they are.

Not done: the Python suite, viewer rows, clippy and gates; blends on curved supports; spline, cone or torus neighbours; a drafted solid with round features beside other pieces, beyond a bore with a pin; `SharedPoint` within one solid; the wording a user reads for the finding.

One correction of my own: my first base comparison ran the new code twice, because two builds shared a target directory. I discarded it and rebuilt; every base figure above is from the separate build. I read nothing by another reviewer of this PR.

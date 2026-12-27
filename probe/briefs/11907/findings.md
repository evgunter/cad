# Review of PR 11907 at e20647ef7e: APPROVE-WITH-FIXES

No MAJOR. I found no pair that meets and lost its glue, no false "shown apart", and no certificate lost or made false by the change. The fixes are one missing row, one tracker row that is wrong about its subject, one new row to file, and doc sentences.

Pushed to `review/a-tangent-glue-where-faces-meet` at 020784eaf6: two rows (`review_11907_*`) and the probe (`probe/review-11907/`, README beside it).

## MINOR

**M1. No row of the PR holds "unread stays glued". DEMONSTRATED, sure.** Mutant: `Stand::Unread` read as `Parted`. All of the PR's rows stay green (topo's, the three in `sweep`, the driven document). It matters: over 4,200 drawn `f64` operations the mutant refuses 5 that build (seed 1613, a tab that holds the line between two stations; `built` -> `CurvedPierceUnsupported`), and builds one body that fails at rest (seed 1156, A u B). A tab between two stations, glued, would be the row. My own row in `one_carrier.rs` is red under it.

**M2. The P1 row `two-tangent-faces-that-no-direction-parts-...`, and "What is left" in the body, describe the residue wrongly. Sure.**
- *"Nothing is left open on the record, so nothing says so"* is false. The pair leaves the name `CandidateRead::Unread` (main left `Stands`). By `editor_core::drive`'s own row `a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns`, a leaf that leaves a pair unread where the witness has it clear is SPLIT. So the row's first consequence ("parts with nothing open, and is refused as a turn") does not follow. BY-INSPECTION for the drive.
- I drove its U pose with the rod coming down into the slot across the place where the boxes meet: 42 of 42 boxes are left open, before and after. `TouchLocusRead::LineOverlap` straddles there and opens the box as well. DEMONSTRATED.
- *"No wrong output was found"* leaves out that it REFUSES at `f64`, in ordinary poses and with no U. DEMONSTRATED: the PR's own rod in a rod, the thin one shortened to z 1 to 1.25 so that its end is flush with the thick one's, seams turned at random: 9 of 200 unions refuse `CurvedPierceUnsupported`. In the two that I traced, one pair of plain quarter/third walls is `Unread` and the others are `Meet` or `Parted`. With that pair read apart, all 200 build, each at volume 0.883573 (pi x 0.5625 x 0.5). Seed 34 of `RINR=1 FLUSH=1`.
- So "no direction parts them" means none of the directions that `faces_apart` proposes.

**M3. Eight drawn scenes now end as a kernel fault where main had a typed refusal. DEMONSTRATED, sure; not filed.** 24 of 7,392 `f64` operations near a touch change their error. In seven scenes `CurvedPierceUnsupported` becomes `ClassificationInvariant` ("single-on-edge crossing without a flanking record", or "odd number of surviving crossing records at a vertex pair"), with nothing open. In the eighth it becomes `GermSectionUnbuilt`; one operation gives `EdgeUndescribed`. The enum's doc calls the first "a kernel bug". All are 3e-8 to 1e-4 off a touch or an end. Least: half a disc of radius 0.5 about (1.5, 1.75), z 0 to 1.0001, with a rod of radius 0.25 about (1.25, 1.75), z 1 to 2; all of A u B, A n B, A - B. The false glue hid it, and the PR did not cause it, but the body says only "another error or another place". It wants a row.

**M4. `glue.rs` module doc and the comment at the call state a false premise for claim 5. Sure, BY-INSPECTION.** "An edge of one of these leaves the other's carrier on either side of the touch" is not true of an edge that lies along the touch line. The seam of the PR's own rod does: it runs along x = 1, y = 1.75, in the wedge's plane throughout, with the pair apart. The outcome is right: that scene certifies whole, and no drawn scene with such a seam went wrong. The edge's own `Lies` pose reads it, not `off_face`. The text should give that as the reason.

## Claims

1. **Holds.** Base against head at `f64`. 1,600 drawn scenes x 6 operations (parallel prisms, sectors and segments of discs, rods laid on caps with tabs, slots and notches, coaxial revolves with cones, spheres and tori, full and partial): 9,600 of 9,600 the same outcome and volume. 7,392 operations with the end of a touch moved about the band: 45 refused -> built, 0 built -> refused, 0 another volume. I checked three of the 17 scenes that now build: their volumes agree with inclusion-exclusion and with a count of points by the shapes' formulas. 534 leave more open, none of them built with nothing open before.
2. **Holds.** 400 drawn boxes of a wall and a flat straight at `stand_along`, the end moved across and along the line from 0 to 30 eps and far: 304 answered with nothing open, 0 members answer otherwise or leave another record. Each member was also held to the shape itself: 0 wrong. Of about 730 whole Booleans over boxes at head, 0 have glue marks that differ from a member's with nothing open, but for the `SharedRunRead` family you filed.
3. **Holds.** Each answer is a proof by itself, and the two exclude each other (a touch within eps against a gap past the band after two pads). The door records one verdict whichever attempt gave it. The order has no effect on the record; see S2.
4. **Holds as drawn, both ways.** 1,500 windows about the wall's trim, by chords, near touches, coaxial arcs and rulings that run along the touch. 1,368 boxes shown off: 0 members part, refuse or differ. Of the held ones 11 have nothing open, and 0 part from a member. (The PR's row filters to "off", so this reverse price was unmeasured.) Cones and splines never reach the step (`reach` is `None`). Torus windows I met only through the coaxial scenes.
5. Outcome holds; the reason given is wrong (M4).
6. No false certificate and no wrong body reached. It is better than main (the name says unread), and it costs refusals (M2).
7. **Mutants**, on merged main:

| mutant | red |
|---|---|
| directions before points | **nothing** |
| a point placed on one face only | 1 topo row, all 3 sweep rows, the document |
| `step` dropped | 2 window rows |
| `step` drops escalations only | the same 2 |
| `Unread` as `Parted` | **nothing of the PR's** |
| a point accepted beside an open reading (`rests_undecided` ignored) | **nothing** |

8. **Holds on main** 3662f32573, merged clean: library and topo's tests compile; the 97 rows of the changed files and their neighbours pass, as do the three sweep rows and the document. `f64` outcomes equal head's on 6,720 operations. On 7,200 near a touch, 6 more build, by main's own changes.

**Pre-existing, same on base (NOTE).** Three false certificates in drawn boxes (seeds 617, 688, 840 of `TIGHT`): a member reads `EntersRead::Enters` or `EndRunRead::At` with another sign, nothing open, same body. Base had two more in the first 129 seeds, of which head certifies one correctly and the other I did not follow up. Leaves also part on `LinkRead::Wedge` (as in your new row) and on `SectorPairRead::Overlap`. I did not check whether the last two families have rows for these poses.

**Price.** I could not reproduce a quarter: over 48 heavier scenes at `f64`, best of 4, head/base is 0.92 to 1.10 (building the operands included). The cost is in the pairs shown apart: 0.8 to 2.4 ms each (five stations, then `faces_apart`), against about 0.1 ms for a pair that meets at its middle. In one 32 ms scene `stand_along` takes 3.6 ms, `off_face` 2.6 and `distinct` 2.4. And yes, placements are asked again (S1).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **S1 (matters most). Q1, sure by reading.** The door has already asked whether the two faces hold the line. `verify_distinct` -> `touch_reach_of` -> `line_runs_through_faces` cuts the stretch at both boundaries and places each run in both faces, and says `SharedRun::NoLength` where they hold none. `record_touch` asks it again (`locus_through_both_faces`). `stand_along` is a third reading of the same stretch, by five fixed points and blind to the cuts. The P1 row names `line_runs_through_faces` as the cure and not that the door has just run it and dropped the answer. It covers lines only, and `NoLength` also covers a meeting at one point, so it does not replace the question as it stands.
- **S2. Q2, Q3, sure.** `stand_along`'s doc gives a reason for asking the points first ("one that a box leaves undecided would say nothing of them"). The door drops an undecided attempt when a later one answers, so the order cannot matter to the record, and the mutant agrees. The order is a matter of price. Likewise nothing holds "with nothing left undecided on the way".
- **S3. Q5, sure.** Same doc: "placed in both, or on the boundary of either" reads as if one face's boundary were enough. The code wants it held by both.
- **S4. Q7, sure.** On a coaxial circle the stretch is a whole period, so stations 0 and 4 are one point placed twice, and the five are four. The doc's "both faces' extents along it hold" is not true there either: no extent round the circle is read.
- **S5. Q1, likely.** `stand` and `stand_along` end in the same eight-line match and the same limit arm, with two verdict names. The module header says "two faces on one carrier" and now holds both questions.
- **S6. Q4, likely.** `crates/topo/README.md` C4 lists `Tangent` as "two, touching along a certified curve" and never says that the faces must meet. `[topo.one-record.boolean]` says it of pairs in general. `parted_by_boundaries` and the rest of `glue.rs` read true.
- **S7. Q7, unsure.** `faces_apart` folds "a reading refused" (`None`) into "not apart", and `stand_along` then ends it `Unread`, a claim that it was decided. `faces_parted` keeps the two apart. `stand` does the same.
- **S8. Q2, sure.** `off_face`'s new doc paragraph and the `step` reason say one thing twice; the longer one is good, and its last sentence is the part a reader needs.

## Ran, and only read

- Ran: everything marked DEMONSTRATED and the tables above, at eps 1e-9 only.
- Read only: the drive's split (its row was not run), `[verdicts.apart]`/`[verdicts.bound]`/`[one-way.region]`, E6, E12, the five tracker files.
- Not done: other eps, clippy and the gates, torus or sphere walls at the unit level, boxes of the general draw past about 160.

---

# Decisions of the orchestrator (2026-12-27T16:25Z)

**Mergeable once the fixes below are in.** Nothing here changes what the door answers.

- **M1: TAKEN.** The reviewer's scene is the row: a tab that holds the line between two stations (seed 1613's pose, written out), glued and built. It goes red where `Unread` is read as parted.
- **M2: TAKEN.** The P1 row and "What is left" are written again:
  1. what an unread pair leaves on the record (`CandidateRead::Unread`), and that a drive splits there;
  2. that it REFUSES at `f64` in an ordinary pose: a rod in a rod with flush ends, 9 of 200 unions, seed 34 as the scene;
  3. S1's cure: the door has just cut the stretch at both boundaries and placed the runs (`line_runs_through_faces`), and its answer is dropped. The row says so, and what that answer lacks (circles; a meeting at one point).
  It stays P1, and it is this lane's next unit after the shared run's far end. Before code: ten lines on whether the runs that the door already has can answer `stand_along` whole, for lines and circles, with the five stations gone.
- **M3: TAKEN as a row**, P1 M: an operation a hair off a touch ends as `ClassificationInvariant`, which is the error of a kernel bug, with the least pose of the report written out. The body names it.
- **M4: TAKEN**, the reason as the report gives it.
- **Mutants that nothing catches.** `rests_undecided` ignored: a unit row where a station is held with a reading left open, or, if none can be posed, the reason in a sentence at the guard. The order of the attempts: with the mend that is already agreed (the middle, then the directions, then the other four), and S2's sentence: the order is a price and nothing else.
- **The three boxes that certify over a member of another sign** (`TIGHT` 617, 688, 840; on main too): run them once with PR 11908 merged, which changes how `EndRunRead::At` is recorded. What is left is a P1 row with its seeds, and which reading, box against member. Search `work/` for `EntersRead::Enters` first.
- **Style.** S1: in the row (M2). S2, S3, S8: TAKEN. S4: TAKEN, a closed circle is asked at four stations. S5: TAKEN where the shared tail comes out shorter than the two. S6: TAKEN, one sentence in C4 that the two faces meet, as `[topo.one-record.boolean]` has it of every pair. S7: TAKEN: a direction whose reading was refused leaves the question undecided and not `Unread`, as `faces_parted` has it, in both functions; if a count moves by it, say so.

Beside the 1e-6 row that is already asked for: all new rows at 1e-9, 1e-6 and 1.37e-12, with their times alone. The orchestrator reads the delta; no second reading by the reviewer.

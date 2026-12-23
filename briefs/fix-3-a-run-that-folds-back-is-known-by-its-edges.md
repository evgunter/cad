# PR 10104: the re-read's findings, ruled

The same reviewer read `ea9289ea5b8` again. The verdict is not mergeable yet, for one finding. Rows: `40f616e57359` on
`scalar/review-folded-run` (`git fetch origin scalar/review-folded-run`), cherry-pick them or take their text.

What held: the rule for two places, the cylinder wall (about 1,540 planes at each ε), the 51 newly building drums
(volumes against a closed form, faces counted by hand on six), no run read as folded that enclosed anything.

## 1. MAJOR, taken: two collinear edges closed by one chord. Main builds two of these scenes and the head refuses them

Row `three_wedges_on_a_slabs_top_one_past_the_others_start_unite_in_both_orders`: green on main, red on the head, at
three ε. Seeds 5564 and 5333 of `slit_slabs_against_touching_lumps`. Main's answers are right (36.425 and 36.1775 by
closed form). So this is not a shape that both trees refuse.

The reviewer proposes that a run whose area reads Zero takes the tie's order where an end faces a tied germ. **Not
taken in that form.** An area of nothing is not a run of no width: two lobes that cancel read Zero too, and a tie would
then order a run that bounds something. The tie does not know which.

**Ruled:** where `ring_winding_order` reads Zero, and only there, the run's *width* is asked. If every edge that
`folds_back` left over is straight, the chord is straight, and each corner left stands within ε of the chord (its distance from the
chord as a segment, decided Zero), then the run bounds nothing and folds back, and the record orders it as it does
now. Otherwise it is refused as now: one corner definitely off, one in band, or a curved edge left.

- **Why it is enough.** The distance from a segment is convex, so a straight edge with both ends within ε of the chord
  is within ε of it all along. What the run and the chord bound is nowhere wider than ε.
- **Why it stands beside the record.** A record says that two places are one. This says that a corner stands on the
  chord, which is the same kind of fact, decided at the same ε, and held by nobody yet
  (`a-chord-past-a-vertex-of-its-own-line-is-not-divided-there` proposes to hold it). When that row lands this
  reading has nothing left to answer; say so in the doc, so that whoever lands it takes this out.
- **Only after Zero**, so no run that winds today asks one question more, and no other record moves.
- It owes its own decision name, a row in the predicate audit, and whatever the gates ask of a new decision.
- On a wall the chord is not computed yet and is taken as the ruling. If that case can reach this reading, say
  what it is measured against; if it cannot, refuse there and say why.

If the code shows this to be wrong or not buildable as said, stop and report with the numbers. Do not fall back on
the wider rule without asking.

Rows owed:
- the reviewer's public row, green at three ε;
- a planted run of two lobes that cancel, area Zero, **with a tied end**: refused. It has to be red under the
  reviewer's wider rule (every Zero goes to the record), so that the difference between the two is held;
- the same run with a corner 5 ε off the chord: whatever it reads, and by which decision;
- the two planted rows that pin the refusal stay green.

And count again, at the default ε, the families you ran, with the seeds that the reviewer used (fresh seeds, 4,108
lines; ask `FROM`/`TO` of the report's two): no op that main builds is refused or changed. If one is left, name it.

## 2. MINOR, taken: three texts

- The body: "No op that main builds is refused or changed" and "Both trees refuse it". Write what the new count says.
- The CLEAVETAIL row: name seeds 5333 and 5564 beside 5086, and what is left of the finding after section 1
  (`LineWedges` in the other order). Its priority stays P2 if nothing that main builds is refused any longer.
- `folds_back`'s doc: the last sentence changes with section 1.

## 3. MINOR, taken: the two unit rows

`a_run_out_along_an_arc_and_back_along_an_edge_winds_by_its_area` and
`a_run_past_one_place_held_by_two_records_folds_back`.

## 4. NOTE, taken: the order inside `slit_tip_on`

Four mutants of it are green. Drop a step wherever the rest answers the same by argument; where two steps can answer
differently, a row that shows it. If neither, one sentence that the order does not matter and why.

## 5. NOTE, taken: a row in the tracker

Seed 6436 of the flush family: "passes no tie and no slit" is reached through the public doors, on all six ops, and main refuses the same six. File it (CLEAVETAIL, P2 unless you find a reason).

## 6. NOTE, taken

The overlong line in `loop_winding.rs`'s module doc.

## Then

Stop the runs that are still going on `ea9289ea5b8`: they would have to be run again. Keep what they have shown so
far. Freeze a new head, and run the list for the merge on it (`briefs/implementer-common.md`), with the
slow keel rows. Report whole. The reviewer reads section 1's change alone.

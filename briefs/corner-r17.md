# Corner fork, round 17: what the round-14 pin found

Read the lane's report whole: `lane/round14-pin-1334.md` on the fork branch (17c48b9af95). The lane worked from my summary of your round-14 replies, not from the replies themselves, because its brief keeps it off `analysis/` branches. Its rows are what you asked for, with one addition, noted at (c) below.

## What it found

1. **`face_extent` is a half turn on both lunes, on main and on r13**, as B expected: 1v3 u (0, π) and 2v1 u (π, 2π).
2. **The root certificate.**
   - On r13 the lune pair is certified at depth 0 by `one_sphere`, which reads "two faces of one sphere meet only on what they share". It reads neither the extents nor any turn copies.
   - On main, 61 splits: 21 pairs certified by `certify_pair_in` and 11 by `one_sphere`, at depths 1–11.
3. **Row 2, the end-to-end row with the extent clause, is green on main and on r13.**
4. **Row 3, the `sheets` unit row, is green on main and RED on r13.**
   - On r13 the own-half cell reads Missed for both lunes.
   - It is CR_INNER under encl: encl alone reads correctly, and so does encl + SLACK2.
   - The trace: lune 1v3's two end enclosures at k = 0 are both s = e = [0, π], so no cell clears both ends. The lane's guess is that an end whose u enclosure is the whole half turn, probably a pole, is let into the end fold.
   - This is invisible today only because the root certificate presents no lune cell.
5. **The mutants** (verdict | row-2 clause 2 | row 3):
   - (a) a half-turn shift. Main: Holds | RED | RED, now certified in 1 split by `certify_pair_in`. r13: Holds | RED | RED, by `one_sphere`.
   - (b) an empty extent. Main and r13 both: Holds | RED | RED, with `certify_pair_in` at the root and 0 splits.
   - (c) dropping the turn-copy search. Row 3 as written stays green, because every cell it asks lies in turn 0. The lane added the own-half cell one turn up and one turn down, and those kill the mutant on main. On r13 those cells are red unmutated, by item 4.
   - **So on main and on r13 alike, the verdict reads "holds" under both (a) and (b).** B said in round 14 that this would answer question 1 "the bad way".
6. **The wedge's inverted pieces are not the cone-top spin.** The spin has no turn copy in it. The −1.57 is a quarter turn, which looks like a far end on the wrong side of the window. That is a guess; the lane has not traced it.

## Questions

1. **Is the verdict under (a) and (b) a soundness finding, or is it correct?** The mutants change the extent the readers hold, not the faces' geometry or trims. If a certificate rests on the faces' trims, or on "one sphere", a verdict that ignores a corrupted extent may be correct. Say which:
   - (i) the verdict is right to hold, because the extent is a reading aid and not the face. Then the extent clause and row 3 are the pins, and the verdict clause comes out of the mutant's must-go-red list;
   - (ii) a certificate trusts the extent somewhere it should not. Then name the arm and the body it would certify wrongly.
   Main shows the same behaviour, so if it is (ii), it is main's, and it gets filed as an issue rather than fixed in this unit, unless you say it blocks.
2. **Row 3 on r13 (CR_INNER).** Is this the same defect the round-16 build carries, since INNER stays in it? What is the fix: should an end whose enclosure spans the whole half turn be kept out of the end fold? Does it change the round-16 build, or can that build run as specified while this is fixed alongside?
3. **Row 3's form.** Should it keep the lane's ±turn clauses? Anything else about rows 2 and 3 before they go into the test file?

Reply in the usual form, with confidence. Nothing to run.

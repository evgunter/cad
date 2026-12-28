**The gate finishes no crossing body made of one solid.** I asked everything the notes left us at its tip, `83a80833290`. It does refuse several sound bodies, listed below. One answer is still running: main's embedding question on SECTARMS's slotted bar.

**The eight two-solid bodies: main refuses none of them, so nothing goes to Ev.**
- Today's main (`d07c30b2d78`) finishes all eight at 1e-9, 1e-6 and 1.37e-12, at the same volumes as the gate.
- Tier 3′ refuses all eight on both trees, so a user who asks it is told. The chamfer body gets `UnrecordedContact`, an edge through a face. The other seven get only `CensusUndecidable`, "cannot yet tell".
- `finish_assembled` on the same parts reports 5 findings and still hands the body on.
- `clearance::embedded`, asked by hand over all the faces, answers `Crosses` on all eight, on both trees.
- They are on the row in **draft PR 12017** (tracker only; head `bddd830c913d29ef708e4547f561be3b87810079`, merge base `6621bdea117db752a965f3dc78e4694e5ebc0f74`, lint ok, no tests run). It is ready, and I push nothing more to it.

## The table
Answers are the same at 1e-9, 1e-6 and 1e-12 unless said. Times are from a debug build on a busy machine.

| body | the gate's answer |
|---|---|
| 1. SECT, face moved to x = 2, 2.5, 3, 3.5 | refused, `BoundaryMeetsItself`, 0.0 s. The sound moves to 1.7 and 1.9 finish at 4.82 and 5.02 |
| 2. EMBEDSMOOTH, six round/keyhole lofts | all refused by the loft: two walls meet at z ≈ 0.543, or 0.457 with the keyhole first |
| 3. SECTARMS bar, gap 0 and 0.5 ε | refused, `LoftError::SelfIntersecting`, the wall with itself, 1 to 2 s |
| 3. bar, gap 5 ε | **sound, refused**: `Budget`, 65,536 pairs, 6v1/6v1; 64, 52, 83 s |
| 3. bar, gap 100 ε | 1e-9 finishes in 13 s. **1e-6 and 1e-12 refused**: `Budget`, 3v1/6v1 in 111 s and 6v1/6v1 in 83 s |
| 3. bar, gap 1e-3 m | **sound, refused**: `Budget`, 5v1/6v1; 122, 145, 147 s |
| 3. slotted bar | not answered. The gate refuses the plain bar first, except at 100 ε and 1e-9, where it has no volume for a ring on a spline face (`VolumeUncomputable`; main's PR 10992 is newer). On main, `embedded` at gap 0 and 1e-9 has run about 15 min with no answer; I'll send it if it comes |
| 4. `block − (rod ⊔ rod)` | refused, `BoundaryMeetsItself` 7v5/10v1 at (0.5, 0, 1.5), 0.2 s |
| 4. `big − (rod ⊔ the block it rests on)` | refused the same way, 7v1/11v1 |
| 4. `block − (rod ∪ rod)` | refused, `EdgeInFace`, gap `Tangent` |
| 4. `(p ⊔ q) ∪ bar`, `∪ block` | can't be asked: the gate refuses `p` and `q` themselves (`SecondOrder` at a vertex, 3v1/6v3 and 4v1/6v3), and main's `embedded` says the same of them. **I read both as sound.** Main now refuses both unions, `JoinedTouchUnsettled` |
| 5. sliver loft, `−` brick at −atan 0.2 | **refused**: `Departure` 10v1/14v7 (920 s); at 1e-6 `Budget`, same pair (694 s); at 1e-12 `Departure` 12v1/14v7 (179 s) |
| 5. `∩` the same brick | **refused**: `Departure` 11v1/15v1 at a vertex; 33, 16, 140 s |
| 5. `−` brick at +atan 0.2 | **refused**: `Departure` 15v1/17v3 at a vertex; 35, 15, 141 s |
| 5. `∩` the same brick | 1e-6 **refused**: `Budget` 5v1/18v5, 726 s. No answer within 1,500 s at 1e-9 and 1e-12 |
| 6. SECTARMS, holes that change sides | refused, `SelfIntersecting`, 0.3 s; the sound twins finish |
| 6. CENSUSREAD, a hole's end through its own wall | every crossing body that was built is refused, mostly `BoundaryMeetsItself`; the sound twins finish. Full set at 1e-9, a subset at the other two. The round-bit holes don't build on the gate, and I did not ask main about them |
| 6. spline barrel, no hole | **sound, refused**: `BoundaryMeetsItself` 3v1/3v1 at its own seam, a false crossing. Open draft PR 10576 describes this one |
| 6. PARTING, the import resting on itself | refused, `TangencyUnread` 11v1/14v1. Built natively it finishes with 1 record |
| 6. SCALAR, torus face with its bit turned | fillet, crowned rim and round on a post are refused (`SecondOrder`, `WitnessUnverified` or `NegativeVolume`). The round groove finishes, which SCALAR's row calls sound. The seamless bands from STEP were not asked |
| 6. cavity through its own wall (PR 11690's review) | refused at every depth, 0 to 0.1 m, at 1e-9 and 1e-6. Within about 1e-6 m (1e-5 m at ε 1e-6) it is `Budget` 1v3/3v1 after 170 to 360 s, deeper `BoundaryMeetsItself`, from 2e-3 m `NegativeVolume`. 1e-12 agrees at 0 and 2 ε; the rest is running |

**Sound bodies lost if the gate landed today:** the bars at small gaps, `p` and `q`, the sliver loft's cuts, and the spline barrel until 10576's fix reaches the gate.

## For the logs
**SECT:** The gate refuses your plain blocks. With the face moved to x = 2, 2.5, 3 or 3.5, the finish answers `BoundaryMeetsItself` at once, at ε 1e-9, 1e-6 and 1e-12, and the sound moves to 1.7 and 1.9 finish at the right volumes. Main keeps finishing the wrong ones until the gate lands.

**EMBEDSMOOTH, the keyhole lofts:** The gate refuses all six of your round-to-keyhole pairs at the loft, at all three ε, and names the two walls and where they meet (z ≈ 0.543, or 0.457 with the keyhole first). That is a second, separate check that the bodies do cross.

**EMBEDSMOOTH, the slivers:** The gate refuses your three-section loft once the leaning brick cuts it, so this sound body would be lost. Three of the four cuts stop at `Departure`, two of them at a vertex, or on the pair budget, after 15 s to 15 min; the fourth ran out of pairs at 1e-6 and gave no answer in 25 min at the other two ε. The uncut loft finishes.

**SECTARMS, the bar:** The gate refuses your bar at gap 0 and 0.5 ε as crossing itself, which is right. It also refuses it at 5 ε and 1e-3 m, and at 100 ε except at ε 1e-9, by running out of 65,536 pairs after 1 to 2.5 min, so your warning holds: these sound bodies would be lost. The slotted bar has no answer yet.

**SECTARMS, the holes:** The gate refuses both of your lofts whose holes change sides, in 0.3 s at every ε, and their sound twins finish.

**IMPORTGATE:** The gate already refuses `block − (rod ⊔ rod)`, as `BoundaryMeetsItself` at (0.5, 0, 1.5), and does not record the touch. Your own fix is on main already (`JoinedTouchUnsettled`, row closed 2026-12-27) and is not in the gate's tree yet; it names the two pieces, which the gate's finding does not, so we suggest keeping it. The gate also refuses `p` and `q` alone (`SecondOrder` at a vertex), which we read as sound bodies that it would lose.

**CENSUSREAD:** The gate refuses every body of `pierced_wall_probe` that has one solid, crosses itself and could be built there, and finishes the sound twins. The round-bit holes were not asked. The eight two-solid bodies still finish, on main and on the gate, because the gate asks each solid alone; they are now rows on `the-at-rest-gate-certifies-embedding` (PR 12017).

**PARTING:** The gate refuses your imported prism across a notch, as `EmbeddingUncertified` (`TangencyUnread`) at the edge's vertex, at all three ε. The same body built natively finishes with its one record. So your test changes when the gate lands, as you expected.

**SCALAR:** With the side bit turned on part of a turn, the gate refuses the fillet, the crowned rim and the round on a post, at all three ε. The round groove finishes, which agrees with your reading that it is a sound body. The whole-turn bands from STEP were not asked.

**PR 11690's reviewer:** The gate refuses the cavity at every depth from 0 to 0.1 m at ε 1e-9 and 1e-6, so the bodies that main finishes up to 1e-3 m stop there. Within about 1e-6 m (1e-5 m at ε 1e-6) it refuses on its pair budget, after 3 to 6 min, and not because it saw the crossing.

12008 is untouched. I have nothing else to do until you say.

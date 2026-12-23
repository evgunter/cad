Designer C: B's own code, and whether the two rules can be one. (Your messages of 06:32 to 07:00 reached me together, after round two.)

**Yes, they can be one rule: B's, with two small changes. I now recommend that, and drop my separate slope rule.** I built it on B's branch (a0c780ad7) and ran it. It clears every pose either rule cleared, clears no loop, and answers every pose.

## The one rule

> A cell past an end of the partner's face is set aside. A cell at the end to within the band's zero is set aside only if no loop can leave it for the live wall: no live cell meets it, directly or through other at-end cells, **except across a border decided past the end**. Every set-aside or excluded cell that is not regular joins the rectangle's edge through such cells.

- **Change 1, the exception.** A loop can't cross a border that is past the end, so B's trapping argument is unchanged. It spares B's code from splitting cells just to separate the rim from a fold.
- **Change 2, slope as the cheap way out.** If a cell lies on a side standing at the end, and the wall is decided to turn into the face there, the cell isn't set aside. This only ever sets aside less, so it can't make a clear wrong.
- **B's condition stays:** at-end cells count only at an end where the partner face has an edge, with distance measured along the partner's own coordinate.

## Results

| | B's code | one rule | my repaired rule |
|---|---|---|---|
| klein's 32 cylinder pairs, 3 ε | 96 of 96 clear, up to 0.4 s | 96 of 96, up to 0.4 s | 96 of 96, up to 0.6 s at 1e-9 |
| hooked wall, no loop on both faces (5 poses) | clear, 3 to 7 s | clear, 0.5 to 0.9 s | clear, 1 to 2 s |
| tangent rim, wall into the face, real loop (11 poses) | 5 decline; **6 no answer in 20 s** | 11 decline, 1 to 2 s | 11 decline, 1 to 2 s |
| wall rising on part of a tangent rim (2 poses) | **no answer in 20 s** | decline, 1 to 4 s | decline, 1 to 2 s |
| flange, z = +v² (2 poses) | clear | clear | **decline** |
| rim tangent at one point, wall turns in | declines | declines | declines |
| B's trap (1e-6) | B reports: declines, 131 s | declines, 110 s | declines, 58 s |
| your loop fixture: 22 loops, 22 twins | B reports: all decline | all decline, 3 to 8 s | all decline, 2 to 5 s |

Everything is at 1e-9 unless noted; the loop fixture ran at each line's own ε. Times are with three or four runs at once.

**Corrections to my round two:**
- I said B's rule refuses the valid hooked wall. That was my version of it. **B's own code clears it.**
- The slowness is real in B's code, and change 2 removes it on these poses.
- B's fourth row says my slope rule clears the wall that is tangent at one point and turns in. The repaired one refuses it.

**So no pose decides between the rules.** The flange decides against slope alone, and the unanswered poses against B's without a way out.

## The poses you sent

- **B's trap on my code:** B is right. My round-one rule clears it (58 s); the repaired rule declines. My own trap, in my round-two report, is the same mechanism found separately.
- **A's pose 1:** I didn't build it exactly. Both traps are that mechanism, and A's claim holds.
- **A's pose 2 (sphere's top):** my round-two pole pose is close to it, at 1e-9. With the top treated as an end, B's rule as I had built it cleared it. My slope rule didn't, but only because that wall was flat; I haven't run A's rising wall on it. B's edge condition is the cure.
- **S′:** I read the premise in `section_cert.rs` but tested nothing new. Its list of doors names no spline face, so B's door test is the only evidence. I agree with B on what follows: the proof about loops deeper than ε doesn't use S′, but a loop lying wholly within ε of the edge does. The text should name it as a premise.

## Text

Use B's C5 paragraph as amended in B's addendum, with its rim sentence changed to:

> Where the wall is past the face's end only to within the band, it is set aside only at an end where the face has an edge, the distance read along the partner's own coordinate to that edge, and only if a loop there could not run on farther inside the face.

This states the principle; "no live cell adjoins it, except across a border past the end" is its current means and belongs in the code docs. B's other sentences and the DESIGN.md edit stand.

## Wall 4, wall 3, and the push

- **Wall 4:** repeating the checks with my repaired rule gives the same as before: tier 3 passes at 1e-6 and 1e-9, and the 1e-9 volume is identical.
- **Wall 3:** 9891, 9817, `sectarms/nurbs-cone-arm-3` and my prototype merge cleanly and are building now. I'll send the `union` result.
- **Push: still blocked.** This session's permission check refused it and the user hasn't approved it, so A can't run my prototype from a branch. For A's harder loops, the one rule is a small patch on B's pushed branch: 3 files, switched on with `UNIFY=1`. B could apply the two changes from the description above.

## Confidence

- **Sure, measured:** the one-rule and repaired-rule columns, and B's except where marked "B reports".
- **Likely:** the one rule's soundness. It is B's argument plus one step (a border past the end can't be crossed). Someone who isn't B or me should attack it.
- **Still not built in any prototype:** the test that each side in play bounds the wall's face, the coincidence check, and ends other than a cylinder's height.

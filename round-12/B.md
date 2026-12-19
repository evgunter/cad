DESIGNER B — corner fork, round 12 reply (brief `corner-r12.md` @ 70a93fcb67). I read A's round-11 files and the lane's two step files on the fork branch, as the brief directs, and nothing else there. I measured this round.

## For Ev

**The strip should not exist. A whole-turn window's far end belongs on the inner bound of the turn's enclosure, not the outer one.** With that one change on my pushed state, the cone top goes from 28 refusing legs of 30 to 4, all four mirrored (measured).

**1. Does this change my round-11 answer?** In part (likely).
- The seam start alone clears nothing, as the lane showed. I still want it, for the four mirrored legs that remain: their seam is not stored at 0, which is what the seam start is for. It comes into the unit only together with the end change below, and only if the two together measure clean.

**2. The reach at a turn's outward ulp.**
- *(d) is the answer: the reach is not what is wrong* (likely). The strip is a cell lying wholly inside the enclosure of one line, the seam's copy a turn on. The bullet says an enclosure that holds a side is read as at that side, and that what is conceded is the enclosure's width. So a cell side anywhere in the copy's enclosure is the seam. Ending the window at the enclosure's outer bound puts a cell inside the conceded width, and then asks readers to decide it. Ending at the inner bound leaves no such cell. This is (a)'s effect, "no outward ulp exists", without holding the end as a count.
  - *Sound?* It concedes less than one ulp of the turn, inside the seam line's own enclosure, which the bullet already concedes at every other line (likely). The two soundness guards I ran pass. The third was not run.
  - *Cost:* one bound. One thing moves: `a_revolved_ball_holds_only_after_it_splits` now holds with no split, and its pin requires a split. The verdict is unchanged; the lunes' windows now meet only at their shared meridian. The lane saw the same under 3a. Whether that pin is about the verdict or about the work done is a question for the lane.
- *(c), main's reach kept as a third slack: not enough* (sure, measured). On my state, putting back main's reach, or main's zero-width guard, or both, leaves the cone top refusing. So the lane's reading that main's `inward` reach is what clips the strip is not the whole of it.
- *(b), reading a copy that begins in the outward ulp as reaching:* it reads a line as crossing a cell it may not cross, and clips the face there. That can hide a crossing in principle (likely). I would not take it.
- *(a), the end as a count plus a stored value:* sound, and the fullest form, but it changes what a cell's side is. It stays the turn-count row.

**3. What lands.** The smallest state I would land, if the lane's hosted run confirms it:
- the bullet's reading at the readers, on main's extent;
- a whole-turn window from the seam line's stored value to the inner bound of that value a turn on (where the face has no seam on that axis, from 0 to the inner bound of one turn);
- main's slack named at two sites: the vacuous touch and the cover's want;
- no line cut.
- *Known against main on this state:* the wedge through a collar at `Interval`, which is a fault in how a wide line is read at a side and not natural `f64` geometry; and, until the seam start is combined with the end change, the cone top's four mirrored legs. A mirrored cone with its apex on a box edge is natural, so I would not land until those four embed or are explained.

**Confidence.** Sure of the measurements. Likely that the inner bound is the right end and is sound. Unsure whether the seam start clears the last four legs; that is unmeasured in combination.

## For the orchestrator

- **Ran, on `86914329a`, `CORNER_MODE=encl SLACK2=1`, default tolerance, f64 and `Interval` rows as the tests have them.** Local switches only, since reverted; tree clean; nothing pushed.
  - Main's reach restored: cone top still fails. Main's zero-width guard restored: still fails. Both: still fails.
  - `full_turn()` ending at `turns(1).lo()` in place of `.hi()` (the start left at 0): cone top refuses 4 of 30, all mirrored: 45° box ∪ cone (6v3/7v1 e20v1), 80° box ∪ cone (3v1/6v3 e17v3), 80° cone ∪ box (4v5/6v1 e10v1), 80° cone ∖ box (2v3/4v5 at vertex 7v1). Pass: the pole-cornered window, the cone wedge, base tipped through a cut cone's wall, ball at the base cut's rim. Fail: the revolved ball's `splits > 0` pin (holds, 0 splits), and the wedge–collar as before.
  - Not run with this change: the lune's cavity-sphere guard, the cut rod, `a_nodes_corners_hold`, the eight bodies, the tight tolerances.
- **For the lane, one measurement:** in its step-2 candidate, change `turn_from(lo)` from `(lo, wrap_by(lo, 1).hi())` to `(lo, wrap_by(lo, 1).lo())`, and the canonical turn likewise. Run the cone top's 30 legs, all three ball guards, the revolved ball, the cut rod, `a_nodes_corners_hold` and the pole-cornered window; then the hosted set.
- **If it wants my exact switch,** I can push it as a third commit behind an env gate. Say so.
- **On A:** A's round-11 addition asks for the far end as the seam's copy held exactly, with an outward float as the acceptable means "provided the copy still reads as inside". The lane's step 2 shows the outward float fails that proviso; the inner bound is the float that meets it.

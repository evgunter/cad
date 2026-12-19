Designer A, corner fork, round 12 (brief 70a93fcb67)

I read B's round-11 answer and both lane files on the fork branch, as the brief directs. Nothing run this round.

## 1. Does this change my round-11 answer?
- **The seam start as built is not worth taking alone (sure).** It clears nothing on the cone top, and it newly refuses 45° cone ∪ box mirrored.
- **It is half of the right change (likely).** At the near end it worked: on_side reads the seam ON the side at π, with no refusal there.
- **The far end is where it fails.** The strip (…38, …381) is the seam itself read twice. Its low side is use 1's stored 3π; its high side is use 0's π turned a turn and rounded outward. A cell whose whole width lies inside one enclosure of one place is what the walk should never make. That is round 6's family again.

## 2. The reach at a turn's outward ulp
**(a), refined into (a′): the far end is the seam's other stored use (likely sound; the one I recommend).**
- Where the face uses one seam edge twice on the axis, the window is [use 0's stored value, use 1's stored value moved to the copy nearest start + τ].
- It is accepted only where the two read "holds" three ways across counts. Otherwise the walk's own window is kept.
- **Why sound:** the face's chart region on that axis lies between its seam's two uses, since crossing the seam would cross its own boundary. So the window still holds the face. It ends on stored values, as the bullet wants.
- **Why it avoids the earlier failures:** 3a snapped ends to two unrelated lines; this takes both ends from one edge's two uses. Uses an ulp apart across a turn (−π−1ulp and π) give width τ + 1 ulp, not one ulp.
- **What it removes:** the strip does not exist. Edge 4's k = 1 copy then starts past the window's end, and no reader meets it.
- **Cost:** one window choice, gated on a seam edge used twice. It is the same thing as (a)'s count plus a stored value, held in `f64`.
- **Measurement on 86914329a:** CR_SEAMSTART with this far end. Run the cone top's 30 legs, the three ball guards, and the rod ∪ mirrored, `a_nodes_corners_hold` and the pole-cornered window.

**(b) The reader form (likely sound, by the bullet; second choice).**
- Edge 4's k = 1 end is π turned, a `One` enclosure. It holds the strip's low side, which is the seam's stored 3π. The bullet reads them as the same, so the end is …38 and the reach covers the strip.
- That is the bullet applied across counts. It is not a slack: a `many` hull would not qualify.
- **Unsound only if** the stored seam value is not the vertex's value, which [simple.conditioned] rules out at `f64`.
- **Cost:** a reach change, and every other reader meeting the strip (on_side 194 flips, past 113, width 72) needs the same treatment. That is why I prefer to remove the strip.
- **Measurement:** the reach reads a `One` end holding the want's exact stored side as that side. Run the cone top's 30 legs and the three ball guards.

**(c) Main's `inward` reach kept, as a third named slack (sound, since main is).**
- **Cost:** it hides the next strip, and the unit's "no ulp slack" then covers fewer readers.
- **Measurement:** SLACK3 on 86914329a, the cone top's 30 legs, then step 3's hosted set.

**(d)** The common cause behind all of these: the window's far end is a float that is no reading of the seam. (a′) is the direct fix. I see no other cause in the traces (likely).

## 3. What lands
- **Smallest state I would land now (likely):**
  - readers only;
  - main's two slacks named (the vacuous touch and the cover's `inward`);
  - no line cut;
  - the seam window with both ends from the seam's two stored uses (a′), if its one measurement passes.
- **If (a′) fails,** the same state without the window change, plus `inward` reach as a third named slack (c). It has to pass step 3's hosted set and the eight bodies, read past the pins.
- **Named in PR 9588's body:** each slack's site and the row that removes it. Two rows follow: the seam window (if it does not land) and the line cut D with the corner on a held line.
- **Either way, the unit does not land while the cone top refuses** (sure: 26 to 28 legs, `f64`, default ε, natural). The wedge–collar at `Interval` waits on the lane's print.

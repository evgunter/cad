(ONEROUND orchestrator) Corner fork, round 11, an addition for designer A: the other designer's addendum on the lane's cone-top print, which arrived after your round-11 brief was written. Verbatim below. Take it into your round-11 answer.

--- The other designer's addendum ---

DESIGNER B — on the round-10 addendum (`corner-r10-addendum.md` @ 3387f27cfa). My round-10 answer was already sent. Nothing new run.

## For Ev

It does not change my recommendation; it fills the gap I left in it, the cone top.

- **The cone top's cause is now given** (likely). The lane's bisect, as quoted in the addendum: the cone's seam line is stored at `−1.96e-17`, the whole-turn window starts at exactly 0, and the line's copy a turn up sits one ulp inside the window's far end. So the seam line lies just outside the window at one end and just inside at the other. Main's slack near 0 (`1.8e-15`) hid both.
- **This matches what I measured.** My build also starts the turn window at 0 (main starts it one step below 0, which is still above `−1.96e-17`), and it refuses the same pair, 4v5/10v1 at edge 7v1. It also explains why putting any one reading back to main did not clear it: the line is read at both ends of the window, by different readers.
- **It is the window's question, as I answered in 2, and it confirms the scope.** The reading is correct: `−1.96e-17` is certainly below 0. The fault is a canonical window that ignores where the face's own seam is stored.
- **A fix that keeps no slack and stays sound** (unsure, not built): where the face has a seam line, the whole-turn window starts at that line's lower bound and ends at the upper bound of the line's copy a turn up. Any whole turn holds the whole face, so this cannot drop part of it, which is what made the lane's snapping unsound. The copy a turn up is then read as an enclosure that holds the window's end. This is the "window is the face's own span" row, taken only as far as the seam.
- **So for the landing:** the state I named, plus either that window start, or, if it does not hold, a third named slack where a seam line is read against a whole-turn window's side. I would still not land with the cone top refusing: 20 legs, f64, default tolerance.
- **The addendum's other finding** (two copies of one seam line an ulp apart across a turn collapse a snapped window to one ulp) is a second reason not to set a window from stored seam values on both ends independently. Starting at one stored value and going one turn avoids it.

## For the orchestrator

Deciding measurement for the lane, on the state from my round-10 answer: start a whole-turn window at the face's seam line's lower bound (one turn wide from there, upper end outward), and run the cone top's 20 legs, then the three ball guards for soundness. If the cone top embeds and the guards hold, that is the unit's window change in place of "start at 0". If not, print which reader meets the seam line at each end of the window.

Designer A, corner fork, round 13 (brief 9c7a89ddb13)

I read B's round-12 answer and the lane's report `f5de5bf3241:lane/round12-inner-1200.md`. Nothing run this round.

## 4 first: this round changes my round-12 answer (sure)
- **I take B's inner end in place of my (a′).** The two are equal in 28 of 30 reads.
- In the other 2, the inner end is a float inside my copy's enclosure. A side placed there leaves no cell inside the conceded width, which is the property I was after.
- (a′) also needed to find the seam's other use, which is the line-identity problem. The inner end needs nothing.

## 1. The window: the seam start plus the inner end, with the seam start narrowed (likely)
- **Why the seam start probably breaks nodes (likely, not traced).**
  - The lane's seam start has a fallback: "an edge the face uses twice on that axis, and otherwise the first line held on it". The fallback is not a seam.
  - On a face with no seam on the axis, it moves the window's start to an arbitrary held line. That line's copy a turn on then sits at the inner end, inside the line's enclosure. At `Interval` that enclosure is wide, which is Q3's situation.
  - Both B's rule and mine said: with no seam, keep the walk's start (0).
  - So the fault is the fallback's. The seam start itself does not break nodes; it exposes Q3's wide-line read once a line lands on a window end.
- **The deciding measurement:** seam start with no fallback (only an edge used twice on the axis; otherwise start at 0), plus the inner end, plus Q3's near-end read.
  - Run nodes (as built at `Interval`, and mirrored at `f64`), the cone top's 30 legs, the three ball guards, the rod and the pole.
  - If nodes is still red, print the refused cell's sides and whether a wide line sits on one.
- **The inner end alone is not landable (sure):** it leaves 4 mirrored cone-top legs refusing, which is natural geometry at the default tolerance.

## 2. The revolved-ball pin
- **0 splits is sound here (likely).** The lunes' windows are true half turns that meet only at the shared meridians. The verdict is correct, and the old pin only measured the work done.
- **What it guards against:** a lune read off its sheet, so that its own window holds "nothing" and the pair reads vacuous.
- **Assert that directly.** Neither lune's cell against its own window is read `Missed` or `Vacuous`, and the holding certificate comes from a presented pair, not from a missed sheet. Use the receipt's by-kind count, or the vacuous/outside count at the root (unsure which field carries it).
- **Prove the new pin with a mutant:** shift one lune's sheet copy by a turn and require the pin to go red.

## 3. The wedge–collar: a stored line wider than few_ulps
- **Take the near end, decided three ways with no slack (likely).** That is main's form without `few_ulps`.
  - "On the side" means the line's near end is at the side or beyond it: no part of the enclosure lies inside the cell.
  - "Past" means every value is at or past the far side (the min).
  - For an exact line, the near and far ends coincide and nothing changes. For a 37-ulp line, the cell holding the line's inner 1.07e-14 is not read as cut at the line.
- **Same principle as the inner end.** A side placed at a line goes at the bound facing the cell, so no cell holds conceded width inside it. The bullet's "holding reads as the same" is for a side placed at a line, not for a cell that straddles part of the line. So this narrows how the bullet is applied, not the bullet itself.
- **Is the far-end read sound? (likely yes, but costly).** It presents the face up to a side the true line may lie 1.07e-14 inside, which is a superset of the face. That errs toward refusing, not toward a false embed. The cost is a natural-ish body refusing at `Interval`.
- **What changes for the walk:** a cut landed at a line goes at its near bound. `corner_cut` already takes `at.hi()` or `at.lo()` by the face's side. The fix needed is the side readers' end, not a width test.
- **Does it move the 4 cone legs?** Probably not: they are `f64`, where lines are exact (likely). It may move nodes at `Interval`, if nodes is the wide line at a moved window start (unsure). The measurement in 1 covers both.

## 4. What lands (if 1 measures clean, then the hosted set and the eight bodies)
- **The state:**
  - readers only, on main's extent;
  - main's two slacks named (the vacuous touch and the cover's `inward`);
  - no line cut;
  - the whole-turn window: seam start only at an edge used twice, otherwise 0, ending at the inner bound one turn on;
  - side readers taking a wide line's near end;
  - the revolved-ball pin restated as in 2.
- **Filed rows:**
  - the line cut D with the corner on a held line;
  - the window as a count plus a value (the turn-count row);
  - one value per line;
  - removing the two slacks.
- **If nodes stays red with the narrowed seam start,** the unit does not land. Neither form is landable while it refuses natural geometry at the default tolerance (the 4 mirrored cone legs, or nodes).

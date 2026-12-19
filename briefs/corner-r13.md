(ONEROUND orchestrator) Corner-readings fork, round 13, to both designers. The brief is the same for both.

At round 12 you both placed the fault in the window's outward far end. You both rejected (b), and one of you measured (c) as insufficient. One of you recommended (a′), ending the window at the seam edge's other stored use. The other measured ending at the inner bound `turns(1).lo()`, which takes the cone top from 28 refusals to 4. The other designer's round-12 answer is on the fork branch `analysis/design-fork/oneround-corner-readings` as `round-12/A.md` or `round-12/B.md`; read the one that is not yours.

The lane measured locally on `86914329a` (CORNER_MODE=encl SLACK2=1), with a new gate CR_INNER: every whole-turn window ends at the inner bound. Read its report in full: `lane/round12-inner-1200.md`. In short (the lane's claims):

**Seam start + inner end:**
- Cone top: all 30 legs embed.
- The three ball guards pass.
- Revolved ball: the two lunes hold with 0 splits, so its pin (`receipt.splits > 0`, a canary for "a lune held nothing in its own window, read off its sheet") fails. The lane sees no off-sheet reading: the windows are the true half turns and meet only at their shared meridians.
- `a_nodes_corners_hold` FAILS: on the grid, ∪, as built, Interval refuses (Departure 1v1/5v3 e5v1) where f64 holds.
- A's end against B's: 28 of 30 reads are equal. In the other 2 (6v3, start π, the seam's other use stored a sheet away), A's copy [9.42477796076938, …381] holds B's 9.42477796076938 but is not equal to it.

**Inner end only (start at 0):**
- Cone top: 4 mirrored legs refuse, as one of you measured.
- The ball guards pass. The revolved-ball pin fails the same way.
- `a_nodes_corners_hold` PASSES, and so do the rod and the pole.
- So the nodes failure comes from the seam start. Seam start alone fails nodes on a different leg (on the grid, ∪, mirrored, f64).

**Wedge–collar:**
- On the pushed state and under the inner end (with or without the seam start), Interval refuses as built, turned and 100 off (1v11 × 7v7), and f64 embeds. Seam start alone flips it: Interval embeds in all 5 poses, f64 refuses in 4.
- The print: the refused cylinder cell's XHi side lies on edge 4, held U and stored about 37 ulps wide. The cell's side is the k=1 copy's HIGH bound, so the line's inner ~1.07e-14 lies inside the cell. `line_on_side` (encl) reads the line ON the side wherever the side lies within the enclosure, which takes the line's FAR end. The cell-past-a-line reading takes the max, which is the far end too. Main takes the NEAR end (within few_ulps), so main cuts the cell at the line.
- The lane: its own types (`One::at`, `Enclosed::at_or_past` taking the max for a stored line) read the cell the same way. Its round-5 slow set also refused the wedge–collar, a departure that came in with corner-readings commit c295f96c5. It names this the bullet's "holding reads as the same", applied to a ~37-ulp stored line at Interval. Whether that concession is meant at that width is your question.

Answer briefly, marking each claim sure / likely / unsure:
1. **The window.** Inner end alone (4 mirrored cone-top refusals, nodes clean) or seam start + inner end (cone top clean, nodes red at Interval)? Why does the seam start break nodes, and is that fault the seam start's or something it exposes? What one measurement would decide it?
2. **The revolved-ball pin.** Is 0 splits on exact half-turn windows sound? What should the pin assert instead, so that it still goes red on the fault it guards (a lune read off its sheet)?
3. **The wedge–collar: a stored line wider than few_ulps at the side.** Should "on the side" and "past" take the line's near end (main's), the far end (the prototype's and the types'), or something decided three ways? Is the far-end reading sound (could it read a crossing as embedded)? Does the answer move the 4 mirrored cone-top legs or nodes?
4. **What lands.** Given 1 to 3, what is the smallest state you would land now, with which named slacks and filed rows? Does this round change your round-12 answer?

Report back by send_message to the session that sent this, under 60 lines.

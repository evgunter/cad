corner-readings: stuck-leg bisect + trace (proto-wt, all runs stopped)

1. BISECT, leg "45° cone, cone ∪ box, turned" only (CR_LEG filter), base CORNER_MODE=encl SLACK2=1, setsid + timeout 600, one binary:
   - r12 (SEAMSTART+INNER): finishes in 6 s
   - + CR_SEAM2 alone: finishes in 6 s
   - + CR_NEAR alone: still running at 600 s (rc 124)
   - + both: still running at 601 s (rc 124)
   => CR_NEAR is the addition that stops the leg finishing. SEAM2 plays no part.

2. TRACE of r12+CR_NEAR (CR_WALKTRACE: a print every 2048 pairs, a per-(faces, cell) entry count, any pair slower than 200 ms; timeout 300):
   - One walk the whole time (walk=1, root frontier 27, first pair 1v5×6v1). It never ends within 300 s.
   - Pairs: 43,008 in 300 s, about 7 ms each in debug, against the 65,536 budget. Discharged 17,179, refused 0, splits 25,837. At this rate the budget is reached about 460 s in.
   - Depth climbs steadily: 34 at 2k pairs, 45 at 10k, 52 at 43k.
   - NOT a loop. Every (faces, cell u/v) key was entered exactly once (seen=1 on all prints), and no single pair took over 200 ms. It is slow because the fold is huge: a level-synchronous blow-up.
   - Face pair throughout: cone face 4v5 against box faces 9v1 and 10v1.
   - Cells at the deepest prints (depth 52):
     a (cone 4v5): u spans the whole turn (4.05…5.37 across prints, each cell ~7.7e-4 wide); v = (-1.726e-4, 1.5700924586837761e-15) or its lower half
     b (box 9v1/10v1): u = (-0.22500000000000359, -0.2247802734375036) [9v1] or (-0.2250000000000016, -0.2247802734375016) [10v1]
   - The pattern across levels:
     - a.v.hi is always the window end, 1.57e-15. a.v.lo halves: -2.76e-3, -1.38e-3, -6.9e-4, -3.45e-4, -1.73e-4, -8.6e-5.
     - b.u.lo is always the box face's window end, a few ulps past -0.225 (the box edge across the apex). b.u.hi closes in on it the same way.
   - Line versus window end: on both cells the line sits on the same side as the window end, inside the cell by a few ulps.
     - cone: the apex line v=0 is 1.57e-15 inside the side v.hi=1.57e-15;
     - box: the edge u=-0.225 is 1.6e-15 or 3.6e-15 inside the side u.lo.

3. CR_NEAR: yes, exactly B's warning.
   - Without NEAR, a strip pair is read at its side (holding), so it discharges or goes Local: r12 finishes in 6 s.
   - With NEAR, the line a few ulps inside the side reads as not on the side, so the pair splits.
   - The cut keeps the side that holds the line, which leaves a strip [v.lo/2, 1.57e-15] that holds the same line again. Each cut halves the strip's width toward the line (2.76e-3 → 8.6e-5 over six levels), and it never separates.
   - The strip is cut along u as well (the whole cone turn against the box edge), so the pair count roughly doubles per level along the line. The walk runs to the budget instead of to a floor or a Local reading.
   - On the box side it is the same strip, at the edge u=-0.225 against its window end.

Probe edits (uncommitted, proto-wt only):
- CR_LEG filter in the cone test;
- CR_WALKTRACE prints in clearance.rs walk() and support_gap.
Logs: ~/.local/share/cad-work/corner-readings/p13_bis_*.log, p13_trace.log.
Revolved-ball pin untouched. Nothing pushed. No processes left running (checked with pgrep).

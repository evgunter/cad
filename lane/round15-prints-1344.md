corner-readings: the two round-15 prints, on the stuck leg (45° cone ∪ box, turned). Diagnostic only. Nothing running. The round-16 build starts next.

PRINT 1 — window ends and the lines at them (r12 ± CR_NEAR; the windows are the same either way)
- Cone 4v5: window u=(π, 3π), v=(−1.4142135623730983, 1.5700924586837761e-15).
  - Where v.hi comes from: none of window_of's row allowance, the extent, or a line. It is the Cone arm's `slant` = offset(apex, axis)/cos(α), the boundary's offset enclosure [−1.4142…983, 1.5700924586837761e-15] (winds_nowhere=true, so not widened to 0). Its hi is the rounding of the turned apex's offset, about 7 ulps of 1 past 0.
  - The apex line: the face holds NO line at v=0. Its held lines are U at π and 3π (the seam 2v3, used twice), U at 2π (7v1) and 3π (9v1), both running down from the apex, plus V at −0.6363961030678926 (10v1) and V at −1.414213562373095 (3v1, full).
  - The apex appears only as a vertex image, v=[0, 0] exact, u=[2π, 3π], and as singular_lines (V, (0.0, 0.0)), exact.
- Box 9v1: u=(−0.22500000000000359, 0.2250000000000028). Box 10v1: u=(−0.2250000000000016, 0.2250000000000016).
  - Where u.lo comes from: the Plane arm's `along`, the boundary's projection enclosure on u_ref.
  - Neither plane face holds an iso line (every edge reads iso None). The edge at u=−0.225 is not stored as a line, so the only enclosure of it is that projection, whose lo IS the window end.

PRINT 2 — r12 without CR_NEAR (finishes in 6 s): how the v.hi=1.57e-15 cell reads the apex
- It never reads the apex as a line: `line_on_side` is asked on that side only about the v=−0.636 line (holding false), never about v=0.
- The 4v5 × 9v1/10v1 pairs certify by arm certify_pair_in at depth 4: cone cells a quarter turn wide in u, over the whole v (−1.414, 1.57e-15]; box cells half its v.

CORRECTION to my round-13 mechanism — please pass to the designers.
I said "a line a few ulps inside a side reads as not on the side". That was inference from the cell shapes, and the diff print does not bear it out.
- I printed every site where CR_NEAR's answer differs from r12's (on_side and past). Over 90 s there are only 12 distinct differences, all `on_side` on cone 4v5 and all at coarse cells:
  - the U lines at π, 2π, 3π;
  - the cell side between π/2 and 3π/2 away from the line (e.g. line 2π vs side XLo at 7.854; line 3π vs side XHi at 5.498);
  - NEAR reads them "on the side" (near=true, r12=false), because within_touch(line, at, −side, (0, ∞)) holds ANY line outside the side, at any distance.
  - There is no difference on v, and none at the apex.
- So CR_NEAR changes the reading of those quarter-turn cells: a line a quarter turn outside the cell counts as on its side. The depth-4 certify_pair_in certificates are then lost, and the walk falls into the strip at v.hi I traced, where nothing certifies before the budget.
- The strip is real, but it is a consequence: the on_side reading is the cause. The window end 1.57e-15 is a slant rounding, not a line. On the box, the "edge" is no line at all.

Probe prints, kept as switches (uncommitted in proto-wt): CR_WINPRINT, CR_SIDEPRINT, CR_DIFFPRINT. Logs: ~/.local/share/cad-work/corner-readings/p15_*.log.

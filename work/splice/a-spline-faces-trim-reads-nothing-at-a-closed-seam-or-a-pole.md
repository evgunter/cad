---
id: a-spline-faces-trim-reads-nothing-at-a-closed-seam-or-a-pole
kind: issue
title: The spline point-in-face door reads a point near a pole of the chart as unsettled
status: open
opened: 2026-10-27
priority: P2
cost: E
---


Filed by the SPLICE lane that built `topo::spline_region`
(PR 5805), from both reviewers of its dual review (r1 NOTE-1, r2).
This is a completeness gap; the reading stays sound.

`Trim::read_window` (`topo/src/spline_trim.rs`, which the boolean's spline
arm and the ring door both read) meters a query's clearance from the trim over a
window round the query, clipped to the chart's knot domain, and first
decides every way out of the window past the band
(`Trim::exits_clear`). On a channel the chart is closed in, the domain's
side is a way out (the cover goes on past it), so:

- **A cell touching a closed channel's seam is never placed.** Its
  window is clipped at the seam with no room, so the exit decides zero
  and the cell reads `Near`. The carrier walk then subdivides it down to
  its floor. A point whose only feet lie in such cells reads unsettled
  (`Trim(None)`) unless a foot is found in a cell clear of the seam. A
  foot's own point placement reads `Near` within about the band, along
  the chart, of the seam, though the seam bounds nothing there.
- **A point within about `du/512` of a pole or a collapsed row reads
  unsettled.** Every window still holds the pole's cell after the six
  halvings, and that cell has no positive arm (`chart_stretch_inf`'s
  inf is zero there), so no window gates.

The fix is to read the window in the cover: wrap it across the seam and
take its arms from the cells on both sides. For the pole, let the
halvings continue past six while the window shrinks toward the query,
or meter by a pole-aware arm. Witness rows would be a face across
`square_tube`'s seam (`spline_region_rows.rs`) read at a point within
`1e-3` of `u = 1`, and a point near a degenerate row of a capped chart.

Moved from SPLICE to SPLICEFACE on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

**The seam half is done**: `Trim::windows` reads a window in the cover, past a
closed channel's seam, and a point on the seam is placed
(`spline_region_rows::a_point_on_a_closed_charts_seam_is_placed`). The pole
half stands.

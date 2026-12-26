---
id: an-honest-ring-a-hundred-eps-off-refuses-on-an-uneven-sheet
kind: issue
title: A ring a hundred eps from another loop refuses as in band on a spline sheet with uneven speeds
status: closed
priority: P1
opened: 2026-12-24
closed: 2026-12-25
---

## Seen (PR 10385's review, 2026-12-24; not re-run here)

A pocket 100 ε from the outline, or from another pocket, refuses
`RingContactEscalated` or `RingPairContactEscalated` on a degree-2 sheet with
an uneven net: control `x = -6, -4, 6` and `y = -6, 3, 6`, whose speeds vary
five times along each axis. All six such cases refuse at 100 ε and pass at
1000 ε. On bilinear, two-cell and skew sheets the same gaps pass at 100 ε.

The gap in metres is a lower bound from the wall's speed over a window
(`Meter`, `meter_about`, `crates/topo/src/spline_trim/loops.rs`), which is
loose where the speed varies across that window. The refusal then says "in
band" of a gap ten times past the band's end.

## Owed

A meter read about the near pair's own place rather than a wide window, or a
finer window tried before the refusal; and a refusal that says "not shown
apart" where the gap itself is not shown to be in the band.

- The sheet above at 100 ε, for a ring beside the outline and beside a ring.

## Closed

A pair of pieces had a window of its own only once it was halved to its gap's
size, some 27 halvings down, and the work cap ran out first. A pair is now
read on its window earlier too, up to 256 times in each walk
(`LoopsApart::way`, `EARLY_WINDOWS`). Those windows are not charged to the
pair's cap, so whatever cleared without them clears. A gap is called in the
band only where an upper bound on it is within the band's end too
(`LoopsApart::shown_within`); otherwise the loops are not shown apart.

- `a_gap_on_an_uneven_sheet_is_read_at_its_own_places_speed`,
  `a_gap_is_in_the_band_only_where_both_its_bounds_are`
  (`crates/topo/src/spline_trim/loops_rows.rs`).
- On a sheet whose speeds vary 60 times, the rings 100 ε off clear as well.
- Bowed arcs 28 to 95 ε apart still refuse on this sheet (142 ε clears), and take their
  halvings: `rings-under-fifty-eps-off-refuse-on-a-very-uneven-sheet`.
- Rings' gaps of 10 to 15 ε still refuse on this sheet, and 20 ε on its slow side, by the skew discount:
  `a-square-spline-chart-with-uneven-speeds-is-charged-as-skewed`.

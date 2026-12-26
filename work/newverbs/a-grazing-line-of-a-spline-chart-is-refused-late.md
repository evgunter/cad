---
id: a-grazing-line-of-a-spline-chart-is-refused-late
kind: issue
title: A line that grazes a spline chart is refused only after thousands of regions
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the second review of PR 10761 (`REPORT-2.md` at 8406396d85e, on
`newverbs/review-screw-line-probes`). A line that grazes a spline chart is
refused, and rightly, but late: a region flat to the band is known for one by
`Walk::within` (`crates/geom-brep/src/curve_face/line_patch.rs`) only once it
lies within the band of one of the frame's two planes, which it leans on.

| over the reviewer's 5,864 lines | visits | lines out of visits |
|---|---|---|
| before PR 10761 | 3,626,972 | 104 |
| with the region's own planes asked in `within` | 252,780 | 0 |
| as it is | 2,121,682 | 58 |

A line that is answered costs the same either way.

**Why the own planes are not simply asked there.** Two things stand against
it:

- A region flat to the band by its own planes may hold a part, or have a
  growth, that reads a crossing. Refusing it loses the answer: line 0 of case
  1,000,752 (`a_region_flat_to_the_band_by_its_own_planes_is_halved`) is
  answered whole and would be refused in part.
- Where every coefficient is decided within the band, the refusal drops what
  the winding was not shown (`Pending::route`), since no boundary there winds
  past the escalation along one of the frame's axes. The winding is read along
  those axes, and a plane turned from them says nothing of it.

**Done when** the refused lines cost near what the second row of the table
says, with that case still answered and what a refusal leaves on the record
still what it rests on.

---
id: a-spindle-faces-cover-is-its-whole-tube
kind: issue
title: A spindle face's cover is its whole tube, so the session box refuses as a limit a body in the box whose tube pokes out
status: closed
opened: 2026-11-21
priority: P1
cost: M
parent: sphere-and-spindle-faces-read-the-one-chart-window
closed: 2026-12-23
---

Found by the r2 review of PR 7225 (MAJOR 1), measured by that PR's lane.

**What.** `topo::cover::face_cover`'s spindle arm is the carrier's tube: the chart window's closed form (`torus_chart_window`) reads a ring torus only. Since PR 7225 the session box refuses as the limit `SessionBoxUnshown` a body in the box whose spindle tube pokes out of it.

**Measured.** In r2's 756-placement differential (14 revolved profiles, ε = 1e-9), 70 of the 85 in-box bodies refused as a limit have a spindle face: the lemon (26), the apple (14), and the two profiles r2 labels torus parts, the D bulge (12) and the lens's outer arc (18), whose arcs revolve with `R < r`. The overshoot is up to the tube's diameter.

**The shape of a fix.** A spindle face's chart window, as a ring torus's is read, so its cover is the patch its boundary spans.

**Why P2.** The session box (PR 7225) refuses a valid body that main admits, wherever such a face's whole carrier reaches past the box. It needs a face whose carrier stands within its own diameter of a box face, so not everyday parts, but site-scale models stand there by design.

Re-banded P2 → P1 on 2026-12-05 by Ev in chat ("feel free to reband those to P1 or P0"), on the OFFER designers' finding that this face kind accounts for 70 of the 85 refusals of inside bodies in PR 7225's sample. It is the source fix for the limit refusal Ev flagged on PR 7225. P1 rather than P0: the refusal occurs only near the 1 km wall, so it is not a normal verb on normal geometry.

## Closed (`boxes/one-chart-window`, 2026-12-23)

A spindle face's cover is its sheet met with the latitudes its chart
window spans (`cover::window_cover`), out to an apex it holds. Its `u` is
read as the whole turn, so a partial revolve's spindle wedge reads its
latitudes and not its sector. `session_box_reach`'s
`a_lemon_in_the_box_reads_its_own_sheet` admits the lemon this row
measured.

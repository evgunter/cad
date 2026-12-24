---
id: a-foot-at-an-acute-crease-on-a-walls-seam-is-inconclusive
kind: issue
title: A curve that lies on a closed wall refuses FootPointInconclusive where the wall's seam is an acute crease
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by the reviewer of PR 10162 (2026-12-23), on main and on that branch
alike.

A degree 1 × 1 wall, closed in `u`, extruded from a ring that starts at
`(0,0), (1,0.3), …`, so that its seam is an acute crease, and the plane
`z = 0.1 + 8x`. The section's carrier is on the wall, and the certificate
refuses it `FootPointInconclusive`. The refusal is typed and no wrong
answer comes of it.

The rest of the ring was not written down. At an acute crease two feet
on either side of the seam stand at nearly the same distance, which is
the likely cause and has not been traced. Whether an acute crease inside
the chart refuses alike has not been tried.

## Done when

The carrier certifies, or the refusal is shown to be owed at a crease of
this angle, wherever the seam stands.

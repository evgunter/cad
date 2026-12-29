---
id: a-slit-from-rim-to-rim-with-a-near-tangent-leg-is-refused
kind: issue
title: A slit from rim to rim of a drum, its edge having a face near the wall's tangent plane, is refused
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## Finding

Found by a review of PR 12004 (`probes/review-briefs/12004-report-1.md` on
`embedgate/review-briefs`, note 6). A part has one edge along a ruling of the unit drum's wall,
from the bottom rim to the top one (heights 0 to 1), and one of the edge's two faces leaves the
wall 1e-2 rad off its tangent plane. The part goes nowhere into the drum (the review's search for
the deepest point finds 0), so the body is valid, and it is refused.

Two of the report's poses, and the mirror image of each (`around` negated),
at ε = 1e-9. Legs are `(out, around, up)`:

| pose | legs | as given | mirrored |
|---|---|---|---|
| azimuth 1.3, wall with no seam, turned about a slant axis | `(0.005800843807588398, 0.599971957853965, -0.06)`, `(0.6, 0.12, 0)` | refused, 8 s | refused, 9 s |
| azimuth 0.7, wall with a seam, as built | `(0.5518357806145755, -0.2355361357276248, 0)`, `(0.005999900000499998, 0.5999700002499991, -0.06)` | refused, 10 s | refused, 10 s |

Every refusal is `Uncertified { shared: Vertex, arm: Departure }`, between the wall and one of the
part's faces at one vertex. The sides pass and no tie is left unread, so the question alone
refuses.

**Handedness is not the cause here.** The report has mirror images that answer differently; these
two pairs do not. Its other poses were not run again.

**An edge that ends inside the wall and crosses one rim passed**: 16 mirrored pairs, from height
0.3 to 1.4 at azimuth 0.7, a leg 0.3 or 0.6 long at 1e-2 and 1e-3 rad, level or rising or falling
by 0.05, the other leg standing off or 1e-2 rad off the plane the other way. The cost there does
depend on the hand. At 1e-3 rad, the seconds each took:

| legs | as given | mirrored |
|---|---|---|
| `(3e-4, 0.3, 0)`, `(0.3, 0.2, 0)` | 22.6 | 3.8 |
| `(6e-4, 0.6, 0)`, `(0.3, -0.1, 0)` | 28.3 | 3.8 |
| `(3e-4, 0.3, 0)`, `(0.003, -0.3, 0)` | 21.8 | 4.1 |
| `(3e-4, 0.3, -0.05)`, `(0.3, -0.1, 0)` | 25.3 | 13.5 |

The report also has most bodies refused below about 1e-4 rad, some on the pair budget after 80 to
120 s. That was not run again.

## Next

- Trace the vertex: which end it is, and the pair of cells that does not part there. Both ends of
  this edge are on a rim, where the slit cuts the wall's visit in two. Whether that, or the leg
  that falls 0.06 over its length, is what matters was not tried.

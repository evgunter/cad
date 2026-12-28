---
id: a-slit-with-a-near-tangent-leg-passes-one-way-round-and-refuses-in-the-mirror
kind: issue
title: A slit whose edge has a face near the wall's tangent plane passes in one handedness and is refused in its mirror image
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## Finding

Reported by a review of PR 12004 (`probes/review-briefs/12004-report-1.md` on
`embedgate/review-briefs`, note 6): a part with one edge along a ruling of the unit drum's wall,
across its top rim, one of whose faces leaves the wall 1e-2 or 1e-3 rad off its tangent plane.
One handedness passes and its mirror image is refused `Uncertified`. Below about 1e-4 rad most
are refused, some after 80 to 120 s, on the pair budget.

**The refusal was not found again.** The report gives no body, and 16 mirrored pairs of these
all passed: an edge from height 0.3 to 1.4 at azimuth 0.7, a leg 0.3 or 0.6 long at 1e-2 and
1e-3 rad, level or rising or falling by 0.05, and the other leg standing off or 1e-2 rad off the
plane the other way.

**The cost is one-sided, and that is sure.** At 1e-3 rad, the seconds each took:

| legs, `(out, around, up)` | as given | mirrored |
|---|---|---|
| `(3e-4, 0.3, 0)`, `(0.3, 0.2, 0)` | 22.6 | 3.8 |
| `(6e-4, 0.6, 0)`, `(0.3, -0.1, 0)` | 28.3 | 3.8 |
| `(3e-4, 0.3, 0)`, `(0.003, -0.3, 0)` | 21.8 | 4.1 |
| `(3e-4, 0.3, -0.05)`, `(0.3, -0.1, 0)` | 25.3 | 13.5 |

So where one pose passes near its budget, its mirror image can be past it.

## Next

- Find the body that refuses, and the pair and cell that take the time. The wall's window is cut
  at an azimuth that a mirror image moves
  (`a-slit-crossing-a-rim-half-a-turn-from-the-walls-seam-is-refused` has its ends), so the cells
  beside the slit are not the mirror's: a guess, not checked.
- A mirror image has to answer as the body does.

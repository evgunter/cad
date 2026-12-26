---
id: an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset
kind: issue
title: An offset spline edge that crosses itself is served: no reading asks one edge against itself
status: open
opened: 2026-12-25
priority: P1
cost: M
---


`topo::shell` and `topo::replace_face_offset` return `Ok` with a face whose
one spline edge crosses itself. `crates/topo/src/edges_apart.rs` reads a
moved edge against every *other* edge of its faces
(`edges_stand_apart`, the loop over `edges[i + 1..]`), and never against
itself. Tier 3 reads no spline edge, so it passes the body too.

**The body** (from the review of PR 10916). A prism of height 3, its caps at
`z = 0` and `z = 3`, whose outline is one cubic B-spline edge and two lines:

- the spline has the control points `(−2.5, 0)`, `(−1.6, 0.5)`,
  `(−0.12, 1)`, `(−0.12, 2.2)`, `(−1.7, 2.5)`, `(−1.9, 4.3)`, `(0, 5.2)`,
  and then the first six mirrored in `x = 0`, last to first. Its knots are
  `0, 0.1, … 1`, clamped, each inner one simple;
- the lines run from its two ends to `(0, −2)`.

So it is a bulb on a neck of half-width 0.197. The review built it as a
STEP file and imported it. No sketch is needed: the wall is the spline's
extrusion, of degree 3 by 1.

At ε = 1e-3:

| `t` | `shell` | the caps' spline edges |
|---|---|---|
| 0.1 | `Ok` | simple |
| 0.2 | `Ok` | each crosses itself twice |
| 0.22 | `Ok` | each crosses itself twice, round a lens about 0.37 long |

`replace_face_offset` of the spline wall alone, by the same distances, does
the same. At ε = 3e-4 the shells refuse `WallReached`, since the wall's fit
runs out first, so the pose is shown at the loose tolerance alone.

**What rests on it.** The shell's reading of two flat walls against each
other (`shell::walls_cross`) and the draft's four readings (`draft.rs`,
"Why the body that comes back does not cross itself") are right for faces
with no such edge.

**The shape of a fix.** One edge read against itself: cut where the curve
has turned by less than half a turn, so that no piece can meet itself, and
the pieces read against each other as two edges that share an end are
(`curve_pair::apart_past_ends`).

---
id: an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset
kind: issue
title: No offset door reads a moved spline edge against itself, so the offset serves one that crosses itself
status: open
opened: 2026-12-25
priority: P1
cost: M
---


`topo::shell` and `topo::replace_face_offset` return `Ok` with a face whose
one spline edge crosses itself. `crates/topo/src/edges_apart.rs` reads a
moved edge against every *other* edge of its faces
(`edges_stand_apart`, the loop over `edges[i + 1..]`), and never against
itself. When the table below was taken, tier 3 read no spline edge and
passed the body too. It now reads the edge of a flat face against itself
(`topo/src/loop_crossing.rs`, "An edge against itself"), so the shell should
refuse where it finishes the body, with nothing said of the wall. This body
has not been run since. `replace_face_offset` finishes no body and asks
nobody else.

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

**The shape of a fix.** `edges_stand_apart` reads each moved edge as tier 3
does: the parts of it that run on (`curve_pair::parts_that_run_on`), each
against the others as two edges that share an end are.

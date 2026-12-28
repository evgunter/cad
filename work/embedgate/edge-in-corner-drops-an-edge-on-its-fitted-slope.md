---
id: edge-in-corner-drops-an-edge-on-its-fitted-slope
kind: issue
title: The gate's edge-in-corner reading drops an edge unread where its spline's fitted slope puts it off the face
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by EMBEDGATE from the code, 2026-12-24, on main `458085c7a7`, while
fixing [the self-touch reading's trust in a fitted slope](../censusread/a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing.md).
**No body has been built that shows it here.**

A spline edge's certificate bounds where the fitted curve runs (within ε of
both faces, its ends on their vertices) and says nothing of its slope. An
extra slope `s` that is gone after a length `h` strays by at most `4/27·s·h`,
so `s = 2.7ε/h` fits inside ε: at a small enough `h`, any slope does. A
direction read off the fit is no evidence.

**The code is on `embedgate/gate` only** (at `fa3f767035`), so the fix goes
there, or to main once the gate has landed.

## What reads the slope

`crates/topo/src/edge_in_corner.rs` asks whether an edge leaving a vertex
runs along a face there, inside its corner, where its bend must then be decided.
An edge its slope puts off the face's tangent plane, and which does not end back
on the face, is dropped unread. For a spline edge that is
its fit's slope, so an edge that truly leaves in the face can be dropped. Whether
two sides are one ray is `tied`'s answer, of the same slopes
([its own row](../restfront/the-tie-check-calls-two-edges-apart-on-a-splines-fitted-slope.md)).

**The bend is safe**: `clears` asks for a certified point of the edge past the
band before it believes one.

## What a fix takes

The direction from the two faces the edge is certified on, with its error, as
the self-touch fix reads it; where the faces give none, the typed refusal this
reader already has. A conic, an ellipse, a spiric and a line keep their own.

A row: an edge in a face's corner, a fit whose slope is off the face by
`2.7ε/h`, which must be found in the corner or refused.

## Read 2026-12-26 (nothing run)

Is the code on main yet? No: `crates/topo/src/edge_in_corner.rs` does not exist on main, and no file under `crates/` names `edge_in_corner`. So this row still describes `embedgate/gate` alone, and nothing on main has the defect by this route.

---
id: a-boolean-or-split-corner-turns-on-a-splines-fitted-slope
kind: issue
title: The boolean's and the splitter's corner sectors are bounded by a spline edge's fitted slope, which its certificate does not bound
status: dispatched
opened: 2026-12-24
priority: P1
cost: H
branch: splitdoor/corner-directions
---

Found by EMBEDGATE from the code, 2026-12-24, on main `458085c7a7`, while
fixing [the self-touch reading's trust in a fitted slope](../censusread/a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing.md).
**No body has been built that shows it here.**

A spline edge's certificate bounds where the fitted curve runs (within ε of
both faces, its ends on their vertices) and says nothing of its slope. An
extra slope `s` that is gone after a length `h` strays by at most `4/27·s·h`,
so `s = 2.7ε/h` fits inside ε: at a small enough `h`, any slope does. A
direction read off the fit is no evidence.

## What reads the slope

A corner's sector is bounded by the direction each of its edges leaves along,
which is `star::Departure`'s, for a spline edge its fit's slope:

- the shared walk round a vertex (`crates/topo/src/star/walk.rs`, line 271), and
  so the boolean's sectors (`boolean/sectors.rs`) and the splitter's
  (`splitting/neighborhood.rs`);
- the fate cut's side (`boolean/fate.rs` `leaving`, line 457);
- whether a corner is within a half-turn (`boolean/reduce.rs`
  `corner_within_pi`, line 3010).

The spline's bend is refused there; its slope is not. A sector on the wrong
side of a plane keeps or drops the wrong part. The result is validated
afterwards, which stops an invalid body and **not a valid wrong one**.

## What a fix takes

The direction from the two faces the edge is certified on, with its error, as
the self-touch fix reads it; where the faces give none, the typed refusal this
reader already has. A conic, an ellipse, a spiric and a line keep their own.

A row: an operand whose corner's edge is a fit with a slope off its faces, cut
by a plane between the slope and the true direction, its volume against the
closed form.

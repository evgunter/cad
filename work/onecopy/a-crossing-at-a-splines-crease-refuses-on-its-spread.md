---
id: a-crossing-at-a-splines-crease-refuses-on-its-spread
kind: issue
title: A crossing at a spline's crease refuses, though it is one point
status: open
opened: 2026-12-24
priority: P4
cost: M
---

Found by `onecopy/walk-touch-spread` (PR 10371). `curve_pair::walk::placed` answers a meeting at no proved angle only where its closest pair is proved within the band of it, and that proof reads a bound on the two curves' curvature about the pair. Across a spline's crease (a knot of full multiplicity) the tangent may jump, and the jump is a term of the bound (`walk::Read::turns_near`; `pose`'s module docs, "Across a full knot"). So a crossing within `2e` of a crease refuses on `PolishRead::Placed` where the crease bends by more than about the sine over `√2`, the sine being the greater of the crossing's angles to the crease's two legs. A smooth knot costs nothing. Before PR 10371 such a crossing was answered, undecided in kind.

Pinned as it stands by `curve_pair/placed_rows.rs`, `a_crossing_at_a_crease_refuses_on_its_spread`. No other test reached one in geom-brep, topo, sweep or editor-core.

**No finished body reaches it.** An edge holds a vertex at each of its carrier's creases, so none lies inside a span, and a meeting at an end is that end and is not held:

- tier 3 refuses an edge whose carrier holds a crease (`ValidationError::CreasedCurve`, `crates/topo/src/validate.rs`), so no operand of a boolean or a split holds one;
- the loft cuts its walls there (`crates/sweep/src/loft.rs`, "A wall cut at its creases");
- the STEP import splits its edges there (`crates/step-import/src/knot_split.rs`) before its own two callers of `meet` run (`knot_split`'s iso lines, and `normalize/singularity.rs`).

**The callers of `meet` that can pass one** are the census (`census/curved.rs`) and check 9 (`validate.rs`, `spans_meet`), on a body that tier 3 refuses for the crease anyway, and whoever calls `geom_brep::curve_pair::meet` directly. No user is behind either, so it is P4.

**What would answer it**: the arcs either side of the crease are each smooth, with a tangent at the crease. Where every direction the first curve takes about the pair stands at a proved angle to every direction the second takes, a chord along either is at least the sine of that angle of the difference, so two pairs within `G` of touching lie within `2G/sin ψ` of each other. The same reading would prove a **crossing** there (`walk::crosses`), or a touch where the crease turns back on the other curve, which is OVOID's kind to say.

That takes the creases in the box, the one-sided tangent and curvature at each, and the angle over the hull of each curve's directions, for every pair of signs. The bound is on the gap `G` and not on the slack, so it is looser where the two stand apart.

**Done when** the pose of that pin answers one meeting, and a crease that touches the other curve and turns back is read by the same rule.

The pin's crease bends by more than that. What is left is this hull of directions, for a wide corner that the other curve crosses both legs of, and the crease that turns back.

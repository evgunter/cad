---
id: an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach
kind: issue
title: An edge that leaves a cone's face from the apex over its interior has its head stop at the apex's reach, so its rest starts inside the band
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
---

Found while mending `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`, which reads a cone away from its apex.

**What happens.** `cuts_in_one_piece` (`crates/topo/src/cell_region.rs`) reads a set of a cone about a piece only where the piece stands farther than the set's reach, past the band, from the plane through the apex. An edge that starts at the apex stands about as near that plane as it stands off the cone, so near the vertex no piece of it passes.

**The witness.** A face of the cone of half-angle 0.5, its azimuths `±1.4` and slants 0 to 1.5 (the apex a vertex), and a line leaving the apex over the face's middle (`surface_stratum_rows::Patch`, asked by `clearance::head_on` at ε 1e-9). The level is 1.1e-8.

| Sine | Head ends at | Off the cone there |
|---|---|---|
| 0.1 | 1.1e-7 | 1.1e-8, its leave |
| 0.5 | 1.29e-8 | 6.5e-9, inside the band |
| 0.8 | 1.12e-8 | 9.0e-9, inside the band |

At 0.5 and 0.8 the rest starts inside the band, so a valid body is refused once the rest ask is wired. The direction is safe: no head runs too far.

**What would mend it.** The cut of one nappe is one piece wherever the ball misses the apex, by the argument at `cuts_in_one_piece`; the apex plane is there to keep the other nappe out. A sharper test of that (`ρ sin α − |h| cos α < √(|c|² − reach²)`, no point of the other nappe in the ball) would admit these pieces. The cone's point door also reads the apex by decisions of its own at the band it is given, which need an argument for a station within the band of the apex.

**Mended** on `embed/head-on-any-carrier`: a head is read by a path of the face's chart, which asks no reach of the carrier, so nothing holds it off the apex. The witness's heads, and those with a side of the face a third of a radian off the edge, reach their leave at every sine from 1e-6 to 0.8 (`surface_stratum_rows::a_head_reaches_its_leave_on_each_carrier_at_f64` and its `Interval` twin).

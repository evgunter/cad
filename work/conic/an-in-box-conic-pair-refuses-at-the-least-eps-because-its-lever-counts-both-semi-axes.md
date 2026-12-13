---
id: an-in-box-conic-pair-refuses-at-the-least-eps-because-its-lever-counts-both-semi-axes
kind: issue
title: An in-box conic pair refuses at the least eps because its lever counts both semi-axes
status: open
opened: 2026-12-13
priority: P2
---


Filed by `conic/far-touch` (PR 9160), as the narrowing the orchestrator ruled on that PR: a typed narrowing, accepted and disclosed.

## Finding

`curve_pair::read_within_rounding_reach` (`crates/geom-brep/src/curve_pair.rs`) reads a pair only where the farther span's lever is at most the band's rounding reach `R` (`Band::rounding_reach`). A conic's lever is the one `Curve3::conic_lever` (`crates/geom/src/curves/conic.rs`) states:
- held at its centre: `|Sᵢ| + a + b` per coordinate;
- held on its arc off the seam's vertex: `|Sᵢ| + 2a + 2b`.

At ε within a few multiples of the least a run admits, `R` is the box (1000 m). So a conic whose stored point plus both semi-axes passes the box refuses at the kernel's limit (`Unsettled::KernelLimit`), although its coordinates stop inside the box.

**Measured** at EPS_MIN (R = 1000 m) and at 5e-13. Each line is centred at its origin over a symmetric span:

| pose | lever | EPS_MIN | 5e-13 |
|---|---|---|---|
| B: circles r200 at (700,0,0), (700,300,0) | 1100 | refused | 2 points |
| C: circle r600 at the origin × a line along x | 1200 | refused | 2 points |
| D: ellipse (500,200) at (300,0,0) × a line along x | 1000 = R | 2 points | 2 points |
| E: ellipse (600,100) at (300,0,0) × a line along x | 1000 = R | 2 points | 2 points |
| F: arc-held (400,200) anchored at (100,0,0), seam turned × a line along x | 1300 | refused | 2 points |
| G: circles r450 at (450,0,0), (−300,0,0) | 1350 | refused | 2 points |
| H: circle r300 at (600,600,0) × a line along x at y 600 | 1200 | refused | 2 points |

D and E read because a lever equal to `R` fits. The door decides `R − L` not negative.

Also on main's `curve_pair::thin_far_rows` at EPS_MIN: the thin row's answered count fell from 990 to 708 at a pinned count. The far row's fell from 512 to 320, there because a centre-held ellipse of semi-axis `R` has a lever of about `2.3R`.

**Why a tighter lever is not free.**
- By Cauchy–Schwarz, a coordinate's terms `a·Uᵢ·cos θ + b·Vᵢ·sin θ` sum to at most `|Sᵢ| + max(a, b)`. But the running bound `Conic::running_point` charges each coordinate against `a + b`: measured at most 9.995 u·(|Sᵢ| + a + b) against a 60-digit oracle, the actual error at most 3.58.
- A distance between two evaluated points spends two such errors. On measured error that is already about 12.4 of the 16 u·L the headroom holds, and that budget rests on measured error, not on a bound.

**The rounding reach's stand-in.** Until `R` is handed down from where a `Tol` is held (ONEROUND's `a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol`), the door reads the session box in its stead: `geom::lever_is_read`, one named place. The same stand-in is poly-torus's `pose::within_reach` (`STORED_FRAME_REACH`), filed on that lane's branch as `the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down`.
- Under it, the narrowing above holds at every ε, not only near the least, and reaches the default ε. A conic whose stored point plus both semi-axes passes 1000 m refuses there: a circle of radius over 500 m at the origin.
- PR 9160 is held on that account. The nine default-ε rows it would turn to refusals are listed on `a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre`.

**The same lever in another reader.** `topo::boolean::reduce::twin_edge` meets the swept span against candidate twin edges. A twin stored in another placement (arc-held off the seam phase, say) can carry a larger lever than the swept span, so at EPS_MIN its reading refuses and the edge falls to `spline_interior` rather than being recognised as a twin.

## Settles when

An in-box conic pair whose coordinates stop inside the box reads at every admitted ε, from either:
- a lever whose per-coordinate terms are bounded tighter than `a + b`, with a running bound to match; or
- an argument that the two-point distance budget holds at a tighter lever.

`curve_pair::far_graze_rows::a_pair_in_the_box_past_its_lever_refuses_at_the_least_eps` then reads instead of refusing, and `thin_far_rows`' counts are re-pinned.

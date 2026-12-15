---
id: nurbs-interval-ders-at-a-wide-parameter-grows-with-translation
kind: issue
title: geom: NurbsSurface::ders at an Interval parameter wider than a point assembles the rational quotient in the absolute frame, so its derivative enclosure grows with the net's translation (0.26 wide at the origin, 54 at 100 m, 5.4e4 at 1e5 m)
status: open
opened: 2026-10-02
priority: P2
cost: M
---


## Found (§5 sweep of `ssi/rational-chart-speed`, 2026-10-02)

**Measured, no consumer known to reach it.** `NurbsSurface::ders`
(`crates/geom/src/surfaces/nurbs.rs`) hulls `SurfaceWindow::ders_in_span`
over the spans an `Interval` parameter overlaps, and `ders_in_span`
sums the homogeneous derivatives `A = Σ N·w·P` and `w = Σ N·w` in the
absolute frame before the quotient rule `S_u = (A_u − w_u·S)/w`. At a
thin parameter the two terms each carry the net's translation times
`w_u`, and their difference cancels it to a rounding width, which is
D4 ¶2's allowance. At a parameter wider than a point the two are
decorrelated enclosures and the translation term stays in the width.

On a cubic × linear wall weighted 1.8 / 0.7 (the fixture
`rational_wall` in `crates/geom-brep/src/ssi/enclose.rs`'s tests), the
`x` component of `S_u` at `v = 0.5` over `u ∈ [0.4, 0.41]` reads:

| translation | enclosure | width |
|---|---|---|
| 0 | [0.650, 0.909] | 0.26 |
| 100 m | [−25.3, 28.5] | 54 |
| 1e5 m | [−2.6e4, 2.8e4] | 5.4e4 |

At `u ∈ [0, 1]` it reads `[−∞, ∞]` at every translation. The thin rows at
`u = 0.4` are 6.5e-15, 1.2e-12 and 1.2e-9 wide: rounding widths.

The SSI chart enclosure had the same shape and was fixed by reading
each derivative coefficient as a difference of control points
(`NurbsBoxes::cell_quotient_numerator`). A grep for `.ders(` /
`ders_in_span(` at an `Interval` hull in `crates/*/src` found no
caller passing a non-thin parameter, but generic `T` call sites
instantiated at `Interval` by a caller cannot be told apart by grep.

## What is open

Decide whether the evaluation lane owes a translation-invariant
enclosure at a wide parameter (a cell-local origin inside
`ders_in_span`, as `NurbsBoxes` and `mesh::chords` do), or document
that it is a thin-parameter door and refuse or flag a wide one.

## Re-homed from FLUX to KNOT (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. KNOT collects the spline, net and fit doors in `geom-core` and `geom`: refinement inside an enclosure, the net-state reads, the NURBS derivative and projection doors, and the fit's refusals and solves. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

## The home (JETFRAME, CLEAR, 2026-11-01)

A rational net's derivatives over a cell now have one home in `geom`:
`net::rational_slope` (first order) and `net::rational_mixed` (`S_uv`),
over hulls read about a point of the cell (`net::cell_origin`,
`net::homogeneous_about`). `NurbsSurface::rect_jet` and
`NurbsCurve3::span_deriv` read through it.

This row's door is different: `SurfaceWindow::ders_in_span` is generic
over every scalar and sums `A = Σ N·w·P` by the basis recurrence at the
parameter itself, not over a restricted net's hulls. Reading it about a
point would need a cell-local origin inside that generic sum (an `f64`
change at rounding level on every caller), or the door refusing or
flagging a parameter wider than a point. Neither is a few lines, so
JETFRAME left it open. A wide-parameter caller that wants a derivative
over a cell has `rect_jet` now.

## Consumers now (SECTARMS, 2026-12-14)

"No consumer known to reach it" is no longer true. `ssi::node::Jets`
reads `jets.net.ders(u, v)` over a box (`crates/geom-brep/src/ssi/node.rs:62`),
as does the sweep's critical-point reading
(`crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs:152`
and `:261`). Through them `node_box`, `grown` and the Krawczyk test read a
Hessian whose width grows with the net's distance from the origin. A
designer measured this on PR 9242's fork.

PR 9242 (Ev approved 2026-12-14) moves those readers onto the cell's
Bernstein derivative nets (`patch_bound::PatchCell::{s_uu,s_uv,s_vv}`).
This is part 2 of the build under
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`. Once
it lands, re-grep for wide-parameter callers before deciding this row's
own question.

## Consumers after stage 2 (SECTARMS, 2026-12-14)

The three readers above now read the wall's jet over a box from each
span cell's Bernstein nets cut to the box, each read as its
coefficients' hull (`ssi::enclose::NurbsBoxes::jet`, over
`geom_core::spline::{CellPointNet, CellSecondNet}` and the regularity
readings' `CellFirstQuotients`):
`ssi::node::read` and `settle_reach` (which read `eval` at the decided
box), and `sweep::critical::along_line` and `node_frame`. `ssi::node::Jets`
no longer holds an interval net. On the osculating pair's box a
sixty-fourth of the chart wide, `φ`'s Hessian entry read 0.054 wide at
the origin, 70 at 10 m and 6.7e9 at 100 km through `ders`; it reads
7.9e-7 at all four (`ssi::node::translation_rows`).

Re-grep (`\.ders(`, `ders_in_span(`, `\.eval(` on an `Interval` net in
`crates/*/src`): every `ders` call left passes a point parameter. One
wide-parameter `eval` remains, `pcurve_cache/patch.rs`'s ruling column
(`chart.eval(cu, …)` with `cu` the whole ruling), a point read, not a
derivative; generic `T` call sites instantiated at `Interval` still
cannot be told apart by grep. So no known consumer reads `ders` at a
wide parameter, and this row's own question, whether the door owes a
translation-invariant enclosure there or should refuse one, is still
open.

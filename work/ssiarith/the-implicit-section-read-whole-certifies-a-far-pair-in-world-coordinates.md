---
id: the-implicit-section-read-whole-certifies-a-far-pair-in-world-coordinates
kind: issue
title: ImplicitSection read whole certifies a far pair's tube in world coordinates, and refuses it at the least eps
status: open
opened: 2026-12-23
priority: P3
cost: M
---


`geom_brep::ImplicitSection::of(partner, wall, domain, band).all()`, given
a far pair as it stands, reads its march about the pair's own point
(`ssi/system.rs`, `ImplicitChartR2::new`, which re-poses the residuals
it marches on) but certifies each branch on the world operands: the
system's grid is the world's, and the chart tube's one-arc walk
(`ssi/one_arc.rs`) reads the partner's form over the world wall's boxes.
Every kernel caller hands `of` operands it has already re-posed
(`pair_section/spline_implicit.rs`, `spline_implicit/curved.rs`), and
`ImplicitSection::read_about` re-poses the pair whole, so only a caller
of the public door on a far pair meets this.

**Measured.** The plane `z = 0.35` across the folded strip, both moved
by `(300.1, −520.7, 700.3)` (`tests/implicit_chart_section.rs`,
`far()`, `strip()`, `level_plane`): on the march branch merged onto the
admission floor (`oneround/march-state-floor`, the floor at
`c11e6f26e8`), `of(..).all()` refuses `TubeNotOneArc { rungs: 20,
cause: Undecided(..), predicate "ssi_tube_one_arc", margin Invalid }`
at ε 1.4e-12 and at `EPS_MIN` (1.367e-12), after 170 to 180 s.
`plane_nurbs_ssi`, `pair_section` and `read_about` on each line
certify the same pair. The one-arc walk is main's (`ssi/one_arc.rs`,
SECTARMS, 2026-12-22 and 23); the floor's branch brought it in with
main at `157b0ba029`, and a bisect puts the refusal at that merge.
Before it (`oneround/march-state` at `34dbfce627`) the same read whole
certified at 1.4e-12 and 2e-12 in under 7 s: the walk's side and end readings
(`one_arc.rs`, `Shortfall::Undecided`) now ask the world wall's
enclosures for more than they hold 900 m out.

**Reach**: a public door only. Every kernel caller re-poses the pair
before it reads it, so no build reaches this.

**What would close it**: `all()` reads the pair about its anchor and
writes the outcome back (`ssi::pose::Anchor::outcome_written_back`,
as `plane_nurbs_ssi_within` in `ssi.rs` does), or `of` takes only
operands near the origin and says so.

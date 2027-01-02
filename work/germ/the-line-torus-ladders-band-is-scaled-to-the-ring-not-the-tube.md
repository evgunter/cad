---
id: the-line-torus-ladders-band-is-scaled-to-the-ring-not-the-tube
kind: issue
title: The line × torus ladder refuses over a band growing as √(ε·R), so rays across a thin tube (r a few hundred ε at R = 1) are set aside even when they lie hundreds of ε clear of the oval
status: closed
priority: P1
cost: M
opened: 2026-11-23
closed: 2027-01-02
pr: 12486
---


Found by the spiric-arc fuzz lane (PR 7655), which measured it over 10,000 seeds per ε. At ε = 1e-6, the abandon rate per ray tracks the case's thinnest feature, min(r, R−r, R−r−|o|), measured in units of √(ε·R):

| thinnest feature | abandon rate |
|---|---|
| < 0.1 | 12% |
| 0.1 to 1 | 29% |
| 1 to 10 | 11% |
| 10 to 100 | 0.9% |
| ≥ 100 | 0.2% |

The f64 lane gives the same rates, so the Interval scalar is not the cause.

This is documented behaviour (`line_torus_roots`: "the band is wide"), so it is a capability improvement, not a defect. A ladder normalised to the tube's own scale could decide rays that lie 700ε clear of the oval. The fuzz's abandon ceiling now reads only rays from cases at least 10·√(ε·R) thick. If this row lands, re-measure and tighten it.

Signed: (GERM orchestrator)

## 2026-12-25 — it refuses an ordinary line that crosses the tube (LEVER, `lever/plane-misses`, PR 11091)

Priority P3 to P1, on LEVER's orchestrator's ruling: the band was priced
above by the rays that may be set aside, and a sketch's line may not be.
Read at `topo::boolean::trace::ray_crossings_to`, on a torus of ring 2 and
tube 1/2.

**A level line in the axial plane, `d` inside the tube's top.** It enters
and leaves each side `2·√d` apart or so (2 mm at `d` = 1e-6), decided far
past the band, and the step onto its first crossing should build:

| ε | refused "the piece grazes the carrier" | in band | builds from |
|---|---|---|---|
| 1.37e-12 | `d` ≤ 1e-7 | none read | 1e-6 |
| 1e-9 | `d` ≤ 1e-6 | 1e-5 | 1e-4 |
| 1e-6 | `d` ≤ 1e-4 | none read | 1e-3 |

(`d` was read at powers of ten.) A line sloped 1e-4 that clears the near
side and crosses the far one is refused too, over a narrower band: at ε
1e-9 up to `d` = 1e-7 clear, and at 1e-6 up to 1e-4. At a slope of 1e-2 it
builds from about 10ε.

**A level line past the top** crosses nothing, and reads the same graze:
at ε 1e-9 up to 1e-7 clear and in band at 1e-5, at 1e-6 up to 1e-4. A
sketch step there says that the frame's plane misses the face, because it
asks the plane before it gives the graze
(`docs/predicate-dimension-audit.md`, F90), so what is left is the lines
in a plane that cuts the torus.

## Read 2026-12-26 (nothing run)

- Which rung refuses the level line of the 2026-12-25 table: rung 1, `Δ`
  over `lever¹¹` with `lever = R + r` (`depressed_quartic_roots`,
  `geom-brep/src/quartic.rs`).
- Worked by hand for ring 2, tube 1/2: the four roots are near `±(2 ± √d)`,
  so two pairs close together at once and `Δ ≈ (2√d)⁴·4⁸`, about `1.05e6·d²`.
  Over `2.5¹¹` the margin is about `44·d²`, quadratic in `d`.
- With `K = 10` that puts Zero up to `d` = 1.8e-7, 4.8e-6 and 1.5e-4, and
  the end of the band at 5.6e-7, 1.5e-5 and 4.8e-4, for ε = 1.37e-12, 1e-9
  and 1e-6. All three rows of the table agree with it.
- The line has `q̂ = 0` (its direction is square to the axis), so it takes the
  biquadratic arm, whose own split margin is `(p² − 4s)/lever³`, about `4·d`:
  linear in `d`, and decided from about 2.5e-9 at ε 1e-9. The rung before
  it refuses first.
- So for this pose the wide band is `Δ` being squared, not only the ring's
  scale: dividing by the tube's scale alone would leave it `d²`. Next step:
  see whether the `q̂ = 0` count can be read from `p`, `s` and `p² − 4s`,
  where `Δ = 16·s·(p² − 4s)²`, before `Δ` is asked.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
Each margin is a distance to the tube, so the band is `Kε` on every ring, and the
level lines of this row's table are answered from 12 ε.

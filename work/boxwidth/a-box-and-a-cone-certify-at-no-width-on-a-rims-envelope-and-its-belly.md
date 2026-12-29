---
id: a-box-and-a-cone-certify-at-no-width-on-a-rims-envelope-and-its-belly
kind: issue
title: A box and a cone standing in its face certify at no width tried: a pcurve's envelope refuses at 1e-3 and the rim's belly on the face at 1e-6
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**Measured** 2026-12-25 on main `dd5bc9d18e`, ε 1e-9, `Sym<Interval>`, drives of one leaf. A box
2 × 2 × 1 at the origin, and a cone of base radius 0.6 and height 1 about z, its base's centre at
(1, 0.9, p), p = 0.8 boxed. It builds at `f64`.

| half-width | open readings |
|---|---|
| 1e-3, −∩∪ alike | `EnvelopeRead::Envelope`, `[0, 3.53e-6]`, first; also `FaceNormalRead::OnCone`, ±1.3e-6 |
| 1e-4 | `ChartIncidence::Line`, `[0, 1.29e-8]`, first |
| 1e-6 (−) | `EdgeFacePose::BellyGraze`, ±3.7e-9, twice; `SpanRead::EndChord`, twice; `EndRunRead::Off` |

- **`Envelope`** is asked by `pcurve_cache::run_harmonic_checks`. Its form is a root over the harmonic's
  coefficients held whole, `√((2a + |c² − b²| + b² + c²)/2)`, so what cancels in it is not seen.
- **`BellyGraze`** is asked by `curve_face::pose::plane_conic`, from `sectors::departure_code` under
  `vtxfac::read_vertex_on_face`. Its form is a large one of `min`, `select` and magnitudes over the
  cone's frame. Which face and conic it is, was not read.
- **Held against the tree that asks a plane's own arc** (`db6968511cd`, in no build of main): not cured.
  The first stopper over ±1e-3 is the same, and over ±1e-6 `BellyGraze` stays and
  `EdgeFacePose::Clearance` is open once besides.

Not known: whether `Envelope` is the cause of
`work/boxfinish/a-flares-rim-over-a-boxed-radius-refuses-its-touch-hull-though-its-gap-is-an-identity.md`'s
second stop, which is the same reading on a torus's rim.

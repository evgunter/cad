---
id: main-red-a-lemon-moved-rigidly-escalates-a-pcurve-envelope-at-1e-12-on-a-seed
kind: issue
title: Main red (1e-12, seed): the lemon moved rigidly escalates a pcurve envelope certificate, so a_finished_revolved_body_moved_rigidly_stays_finished refuses its image
status: open
opened: 2026-12-08
priority: P2
cost: M
---


Found by HELDRECORDS' hosted probe of sweep's slow set at ε 1e-12 (PR
8724's measurement, merge base `68635fc5a`, run 47949992826), and
replayed locally on PR 8724's head `f6e6526f9`: red on both, so it is
main's. The PR's head run drew another seed and was green.

## What

`crates/sweep/tests/a_finished_revolved_body_moved_rigidly_stays_finished.rs`,
`a_finished_revolved_body_moved_rigidly_stays_finished_with_its_home_volume`
(its assertion at line 115), with
`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0xc746e656d45c9c67 CAD_FUZZ_EFFORT=1`:

> the lemon revolved fully, turned −2.1263 about
> (−0.7424, −0.7556, 0.6613), shifted (−105.26, −3.86, 111.40) is
> refused: `Pcurve { finding: Certify { half_edge: HalfEdgeKey(1v1),
> error: Escalated { check: Envelope, sample: 0 } } }`, margin
> `1.0033e-12` against the band `(1e-12, 1e-11)`, predicate
> `pcurve_envelope`.

The moved lemon's pcurve envelope certificate reads its first sample just
past the zero band, about 150 m from the origin. No Boolean is involved.

## Not yet known

Which merge turned it red, and whether the envelope's margin is levered
at the shift (a frame cost, the class
`work/partframes/a-body-records-its-parts-in-their-frames.md` owns) or
at the body.

- 2026-12-20 — another seed, same class: nightly run 50585610945
  (`3cee88e99a`), ε 1e-12, the lemon revolved fully, turned −2.0864
  about (−0.641, −0.559, −0.440), shifted (160.6, 241.4, 190.8), is
  refused on `Pcurve { finding: Certify { half_edge: 1v1, error:
  Escalated { check: Envelope, sample: 0, … } } }`. Replay with
  `CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x585f5131d3e9cf5e
  CAD_FUZZ_EFFORT=1`. A hosted probe on main `984fda1259` drew another
  seed and was green. (BOXFINISH nightly-1220 lane, `boxfinish/nightly-1220`)

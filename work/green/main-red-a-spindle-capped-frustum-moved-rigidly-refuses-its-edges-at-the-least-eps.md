---
id: main-red-a-spindle-capped-frustum-moved-rigidly-refuses-its-edges-at-the-least-eps
kind: issue
title: main red (least ε, seed): a frustum with a spindle cap, revolved fully and moved rigidly, refuses its edges' certificates
status: open
opened: 2026-12-26
---

`a_finished_revolved_body_moved_rigidly_stays_finished::a_finished_revolved_body_moved_rigidly_stays_finished_with_its_home_volume`
(`crates/sweep/tests/a_finished_revolved_body_moved_rigidly_stays_finished.rs:115`)
fails on main at `2fbbdaef7aa` with `CAD_TOLERANCE_EPS=1.37e-12
CAD_FUZZ_SEED=0x2a6635460773df07 CAD_FUZZ_EFFORT=1`. The frustum with a
spindle cap is refused where it is moved some hundreds of metres:

> EdgeCertification { edge: EdgeKey(4v1), error: AnalyticRung3(KernelLimit {
> operand: Cone, bound: 2.40e-12, .. stop: Stall, width: 4.32e-12, extent: 566
> }) }

and the like at its other cone and spindle edges. The bounds are one to three
times ε, at coordinates where an ulp is about 5.7e-14. The same seed passes at
1e-9 and 1e-6.

`main-red-a-lemon-moved-rigidly-escalates-a-pcurve-envelope-at-1e-12-on-a-seed`
is the same test on another body and another certificate.

Found by the NEWVERBS lane `newverbs/profile-regions` (PR 10225), which fails
with the same text.

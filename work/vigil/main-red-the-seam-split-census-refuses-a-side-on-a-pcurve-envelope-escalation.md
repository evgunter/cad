---
id: main-red-the-seam-split-census-refuses-a-side-on-a-pcurve-envelope-escalation
kind: issue
title: main red (slow set, default eps): the seam-split census's side refuses on a pcurve envelope escalation at φ −2.83, ψ 2e-7
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [the-seam-split-census-builds-no-pose-at-1e-12-so-neither-of-its-claims-can-fail-there]
---


Filed by HELDRECORDS' `stack-land` lane (PR 7481's review, n1), 2026-12-06.

`sweep::all an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
(slow set) is red on main `b6f1de8573` at the default ε (probe run
47699449073), and on PR 7481's head alike:

```text
φ -2.8304347826086955 ψ 2e-7 L 0 sign 1: a side refuses on the ellipse's own rounding alone:
NotFinished { findings: [Pcurve { finding: Certify { half_edge: HalfEdgeKey(31v1), error: Escalated {
check: EnvelopeTerm(FidelityV), sample: 0, cause: Indeterminate { margin: 1.8626460093257347e-9, ...,
band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: Some("pcurve_envelope") } } } }] }
```

A half's pcurve certification escalates on its envelope term in the
band, so the side refuses. The test reads that as a refusal on the
ellipse's own rounding alone. Two earlier rows held this test's
default-ε red and are closed:
- `work/green/main-red-the-aimed-ray-seam-split-census-misses-its-settle-floor.md`
- `work/green/nightly-reds-default-eps-behaviour-rows.md`

The open CIW row on it (`the-seam-split-census-builds-no-pose-at-1e-12-...`)
is about 1e-12 only.

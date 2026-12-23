---
id: main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed
kind: issue
title: Main red (1e-12): the lens sliver's Interval row has refused its turned pose on a carrier residual since PR 9520 landed it
status: closed
opened: 2026-12-20
priority: P1
closed: 2026-12-23
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`topo::all`
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval::a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose`
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`,
the pose loop near line 121) is red at ε = 1e-12, green at the default
ε. The turned pose's split refuses on a carrier residual whose
enclosure straddles zero by about one ε:

```
the sliver turned, at Interval: splits: Join(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: SurfaceResidual { surface: SurfaceKey(1v3) }, sample: 6, cause: Indeterminate { margin: MarginDiag(Enclosure { lo: -1.1783551074099363e-12, hi: 1.1780408933463631e-12, ... }), ..., band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("carrier_on_surface_1") } } }))
```

The `at_f64` row of the same file is green at 1e-12.

## The merge

**PR 9520 (`embedcorner/lens-one-vertex`, merge `6ef00e5afd`), which
added the file.** Hosted `probe.yml`, ε 1e-12, slow set: red at the
merge (run 50618200721) and at every later merge probed and on main
`984fda1259` (run 50615713287). It has never been green at 1e-12 on
main. Related but not this: the open
`the-gated-split-of-a-sliver-refuses-on-its-cap-and-section-tangent-at-their-one-vertex.md`
is the drum's tangent split refusing Departure, not this residual.

## Reproduce

```
CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p topo --ignore-default-filter \
  -E 'binary_id(topo::all) & test(a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval::)'
```

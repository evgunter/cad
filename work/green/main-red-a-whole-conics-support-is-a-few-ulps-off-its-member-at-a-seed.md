---
id: main-red-a-whole-conics-support-is-a-few-ulps-off-its-member-at-a-seed
kind: issue
title: Main red at a fuzz seed: a whole conic's f64 support reads past its slack against the member at Interval
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---

`geom cover::tests::whole_span_rows::a_whole_conics_support_holds_every_member`
(`crates/geom/src/cover/tests/whole_span_rows.rs:130`) fails with
`CAD_FUZZ_SEED=0x8b75067066b6a0f9 CAD_FUZZ_EFFORT=1`:

    #251 tilt 1.7702222377758823e0: f64 reads 1.1890895032125843, the member Interval(DInterval { lo: 1.1890895032125812, hi: 1.1890895032125857, dec: Com })

Reproduced on a clean main (`2bb9fd29fc`) at ε = 1e-12 by the probe
https://github.com/evgunter/cad/actions/runs/51338360866, with the same
message as the pull request's run. First
seen on PR 10061 (run 51324942123).

The row asks the `f64` reading to stand within `4ε` of the conic's scale
of both ends of the member's enclosure. The reading is inside the
enclosure, `1.4e-15` below its top and `3.1e-15` above its bottom, and
the enclosure is `4.5e-15` wide. So the question is whether the slack
should admit the enclosure's own width, or the enclosure is wider at
this tilt than it should be. Not looked into.

## Closed (2026-12-24, tracker clean-up): fixed

The same finding as `a-whole-conics-support-fuzz-reds-on-a-seed-at-a-few-ulps`, closed on 2026-12-23: the row now asks that the `f64` support lie in the member's enclosure, with no slack. This seed's reading lies inside it.

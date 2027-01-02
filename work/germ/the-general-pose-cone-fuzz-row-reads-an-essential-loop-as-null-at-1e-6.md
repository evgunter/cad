---
id: the-general-pose-cone-fuzz-row-reads-an-essential-loop-as-null-at-1e-6
kind: issue
title: At eps 1e-6 the general-pose cone fuzz row traces an essential loop where the arm classifies a null one, at seed 0x931b0e19f09c1358
status: open
opened: 2026-12-23
priority: P1
---


Met by SECTARMS's torus gap lane (2026-12-23) running topo's section rows
at ε 1e-6. It fails alike, with 4 mismatches, on main `9daae21df7`.

`topo boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/cone_pair_search.rs:1274`) fails
with 4 mismatches, all on one draw, "cone near a tangency", half-angles
0.4312 and 1.1167, margin −0.2998. On the partner's chart it traced
`[Unbounded, Unbounded, Essential]` and classified
`[Unbounded, Unbounded, Null]`, and three witnesses are not each on a
traced component of their own.

```
CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x931b0e19f09c1358 CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p topo --ignore-default-filter \
  -E 'test(=boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section)'
```

**Owed.** Say which side is wrong, the trace's or the arm's, and pin the
pose. If it is the arm's classification, this is P0: the arm then answers
wrongly.

## 2026-12-29: another seed at 1e-6 (SECTARMS, the run on two nets)

`CAD_FUZZ_SEED=0x80ac1c03b039a55e CAD_FUZZ_EFFORT=1` fails with 3 mismatches on
one "cone near an apex" draw: apexes about `(1.656, 0.571, 1.568)` and
`(2.963, -2.329, -0.267)`, slopes 0.1238 and 0.1434, margin −0.1951. On the
partner's chart it traced `[Essential, Essential]` and classified
`[Null, Null]`. At 1e-9 and at 1e-12 the seed passes. That branch changes no
section code, and main was not run on the seed.

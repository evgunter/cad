---
id: main-red-a-whole-conics-support-strays-past-four-ulps-of-its-members
kind: issue
title: main red (fuzz): a_whole_conics_support_holds_every_member finds an f64 support further from its member's far end than the row's 4 ulps, seed 0x46088fa192f4b999
status: open
opened: 2026-12-23
priority: P2
cost: E
---


`geom`'s `cover::tests::whole_span_rows::a_whole_conics_support_holds_every_member`
(`crates/geom/src/cover/tests/whole_span_rows.rs:130`) draws a new seed on each
run, and `CAD_FUZZ_SEED=0x46088fa192f4b999` fails it:

```
#143 tilt 1.7604552269855431e0: f64 reads 1.4638266003720206, the member
Interval { lo: 1.463826600372018, hi: 1.4638266003720226 }
```

Found by PR 9946's kernel job (CI run 51346588014, default ε). It is main's:
probe run 51359006876, on main at `d20741ea7c` with the seed pinned, fails at the
same case with the same three numbers.

The `f64` reading lies inside the member's enclosure. What fails is the row's own
bar: the reading may stand at most `4·EPSILON·scale` from each end of that
enclosure (`slack`, `scale` the centre's coordinates plus the semi-axes), and here
the enclosure is about `4.7e-15` wide. So the bar is met only where the interval
evaluation is itself that narrow.

## Fix

Work out the rounding the support's `Interval` and `f64` evaluations can take on
over `scale`, and state the row's bar from it; or, if the enclosure is wider than
it should be, narrow the evaluation. Pin the seed's case as a deterministic row.
Fuzz replay: `CAD_FUZZ_SEED=0x46088fa192f4b999 CAD_FUZZ_EFFORT=1`.

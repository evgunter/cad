---
id: a-wild-chamfers-fit-stands-off-its-band-past-its-certificate-at-one-seed
kind: issue
title: A chamfer's fitted band stands 9e-4 off the test's own band, and its certificate says 7e-6, at one seed
status: open
opened: 2027-01-02
cost: E
priority: P1
---

## Shown by

`crates/geom-brep/src/blend_fit/kinds.rs`,
`a_wild_crossing_is_refused_or_its_bound_holds`:

```
CAD_FUZZ_SEED=0xafe6f71329bf1561 CAD_FUZZ_EFFORT=8 cargo test -p geom-brep --lib --features test-support \
  a_wild_crossing_is_refused_or_its_bound_holds
```

It is red at the default ε, on main at e0adbc45957 too. At effort 1 the same seed is green: the case is
past the first twelve. 42 runs at other seeds, each of effort 8, were green.
The review of PR 12440 saw it red once in a full run and did not keep the
seed, so that may be another case.

The case is a chamfer of 0.55 m between a plane and a ring (radii 9.66 m and
2.88 m), fitted at 1.25e-5. The fit's farthest point from the test's own band is
8.96e-4 m, and the certificate's `hull_sup` is 7.15e-6 m. The two rows along the
supports stand 2.1e-7 and 2.6e-7 m off them, inside their bounds.

## What is not known

Whether the certificate is wrong or the test's reading of the band is. The
rows are right, and a chamfer is straight between them, so a fit whose rows
were the right ones would be right between them too. So either the two rows
are paired at the wrong points, which is a wrong certificate, or the test's
oracle pairs them at another spine. If the certificate is wrong, a body is
built 125 times farther off than it is told to be, in silence.

## Done when

It is settled which of the two is wrong, that one is mended, and the case
stands as a row of its own.

---
id: a-blend-rows-search-for-the-nearest-section-stops-short-where-the-band-folds
kind: issue
title: A blend row's search for the nearest section stops short where the band folds, and the row is red at a seed
status: open
opened: 2027-01-02
cost: E
priority: P3
---

## Shown by

`crates/geom-brep/src/blend_fit/kinds.rs`,
`a_wild_crossing_is_refused_or_its_bound_holds`:

```
CAD_FUZZ_SEED=0xafe6f71329bf1561 CAD_FUZZ_EFFORT=8 cargo test -p geom-brep --lib --features test-support \
  a_wild_crossing_is_refused_or_its_bound_holds
```

It is red at the default ε, on main at e0adbc45957 too. At effort 1 the same
seed is green: the case is past the first twelve. 42 runs at other seeds, each
of effort 8, were green. The review of PR 12440 saw it red once in a full run
and did not keep the seed, so that may be another case.

The case is a chamfer of 0.55 m between a plane and a ring (radii 9.66 m and
2.88 m), fitted at 1.25e-5. The row reads the fit as 8.96e-4 m off the exact
band, where the certificate's `hull_sup` is 7.15e-6 m.

## The certificate is right, and the row's reading is not

The fit stands 1.4e-7 m off the band there. The row holds a section of the exact
band against the nearest section of the fit, which it looks for by `least`: 513
places, then smaller steps about the best. At this section the distance has two
least places, 0.64061 and 0.64389 along the fit, and the search stops at the
worse:

| | place | farthest foot |
|---|---|---|
| `least` | 0.640607 | 8.96e-4 m |
| 20,001 places, then the same steps | 0.643891 | 1.4e-7 m |

The other three sections that the row takes, and every reading from the fit to the
band, agree under both searches to seven digits, all under 5.5e-7 m.

Two such places stand close because the exact band folds (a foot goes back by 0.17 of
its spine's step at the worst). That a fit of a folded band is admitted is said already
(`blend_fit.rs`: "what it fits still folds").

## Done when

The search finds the nearest section where the band folds, by the two or three best
places of the grid and not the one, and this case stands as a row of its own.

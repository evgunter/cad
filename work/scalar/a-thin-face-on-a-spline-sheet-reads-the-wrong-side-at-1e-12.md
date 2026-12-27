---
id: a-thin-face-on-a-spline-sheet-reads-the-wrong-side-at-1e-12
kind: issue
title: A thin face on a spline sheet reads the wrong side at 1.37e-12, for one seed
status: open
opened: 2026-12-27
---

`topo`'s `spline_trim::side::side_rows::seeded_thin_faces_are_read`
(`crates/topo/src/spline_trim/side_rows.rs:1474`) reads a face that a point
stands clear in as `Negative`, where it is `Positive`. It is an answer, and
not a refusal:

```
CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0xdf5001452cd8a927 CAD_FUZZ_EFFORT=1
case 10: left: Negative, right: Positive
```

Case 10 is a strip 1.5 ε wide with a wider bump along one side
(`thin_shape`, family 3), on the sheet whose metric varies fiftyfold.

It is rare. The same seed passes at ε = 1e-9, and the seeds 1 to 60 pass at
1e-9, 1e-11 and 1.37e-12 (56 cases each). It was red at `573f509ae3c`, and is
red alike with the unit that met it
(`work/newverbs/a-screw-wall-cut-square-keeps-its-screw.md`), which changes
nothing that a sheet which is not a screw's wall is read by. Where the reading
goes wrong was not looked for.

`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`
is about a point that the search does not find, which refuses.

**Done when** the seed reads `Positive` or refuses, for a stated reason, and
the case is a row of its own.

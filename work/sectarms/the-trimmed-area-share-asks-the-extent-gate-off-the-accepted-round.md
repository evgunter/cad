---
id: the-trimmed-area-share-asks-the-extent-gate-off-the-accepted-round
kind: issue
title: The trimmed area share's gate half is unpinned, and the gate is now asked off the accepted round
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-21
---


Found by the second re-review of PR 9425 (merged into `sectarms/one-image-function` at `de2b6a50b4`). Neither finding blocked the merge.

## N1: no row pins the gate half of `area_settled`

`crates/geom-brep/src/props/quad/trimmed.rs:318-319` keeps the share's enclosure only when `face_extent::<T>` accepts it **and** `hi ≤ 3·lo`. If the `face_extent` call is removed, all four area rows stay green. That call is what makes "a face the 7537 layout accepts is accepted" hold by construction. It only matters for a sliver whose share has `hi ≤ 3·lo` yet sits in the gate's band, and no current fixture is one. Owed: a fixture of that shape, as a row that goes red when the gate half is dropped.

## N2: the extent gate is no longer asked only of an accepted round

The share check asks `props_quad_face_extent` wherever `hi ≤ 3·lo` holds, whether or not the share then settles. An undecided reading is swallowed by `is_ok()`. These sentences are now stale:

- `crates/geom-brep/src/props/quad/run.rs:570-574` ("a sign walk does not");
- `crates/geom-brep/src/props/quad/rational.rs:287` ("asked of the round it accepts");
- `docs/QUAD-MEASURE-SPEC.md` R1.

`docs/K-REPORT.md` and `tools/k-lint/src/lib.rs:100` quote this predicate's sample count and minima. These will read differently when next re-measured, and no per-PR job re-takes them.

The style notes are recorded too:
- the bare `f64` comparison `hi ≤ 3·lo` (Q7) decides which enclosure the face gets;
- the factor 3 is an unnamed literal in both the code and the test (Q2).

## Closed (2026-12-26, `quad/area-refines`)

`area_settled` is gone, and both findings with it. The extent gate is asked of
an accepted round, and where that round's area straddles the gate the area is
refined first (`quad::Run::ask`).

---
id: an-agreeing-ladder-passes-a-face-whose-search-for-a-point-was-left-open
kind: issue
title: An agreeing ladder passes a face whose search for a point ran out on no margin, and the record does not say so
status: open
opened: 2026-12-26
priority: P1
cost: E
---

**By reading (main f53f2eb43b). No document is known.**
`stands::face_interior_point` says whether a point tried was left undecided
(`Offered::open`), since a ray walk that settles nothing, or a spline edge whose
pieces ran out, leaves no escalation (`certified_in_face`). `climb_cells` reads
`open` under `Route::Dropped` alone. Three readers drop it:

- `witness_rung` passes a face that offers no point, open or not, so
  `ladder_agreeing` answers on the other witnesses and nothing says that this one
  may have disagreed. Check 10 reads it (`witness_insides_everywhere`), and its
  premise, that no shell crosses another, is the thing checked;
- `ladder` under `Route::Kept` (`witness_insides`). A shell with no side is then
  refused (`PieceSortError::WitnessTouching`), so this one builds nothing;
- `planar_interior_point`, for `side_reader::aim_at`, where it picks a ray.

A leaf whose search ran out where the witness's did not is not split either, as no
mark is left.

Beside `work/attempts/two-ladders-in-a-row-certify-past-a-rung-that-the-box-and-its-witness-both-leave-open.md`,
which is about rungs that are named.

**Done when** the agreeing ladder leaves such a face open, with a row.

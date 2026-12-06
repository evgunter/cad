---
id: main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64
kind: issue
title: Main red at e375bda8e: a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose refuses its union on the grid as built at f64, Uncertified at a vertex alone
status: open
opened: 2026-12-05
priority: P0
cost: M
---

## Finding

Found by EMBEDCHART's `embedchart/clip-end-k` (PR 8328) and confirmed by
its review B (`origin/embedchart/clip-end-k-review-B`) on main
`e375bda8e` alone, at the dev profile with opt-level 1.

`sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
(`crates/sweep/tests/band_planar_oblique_fillet.rs`, its assertion near
:684) fails:

```text
the brick's Union on the grid, at f64, as built:
Refused(Uncertified { a: FaceKey(10v1), b: FaceKey(12v1), shared: Vertex(VertexKey(18v1)), arm: Departure })
CellReceipt { candidates: 47, discharged: 700, refused: 1, splits: 654, outside: 91, certified: 133, by_kind: 13, .. }
```

It passed on `embedchart/clip-end-k` merged with main `4b70ad079`, and
fails on that branch merged with `ba98c9e1d` and on main `e375bda8e`,
so a merge between those two turned it. Not traced. The test is in the
`ci` slow set (`.config/nextest.toml`), so the PR gate runs it only for
a diff that names it or edits its file; the nightly holds it. Filed here
because EMBEDCORNER's rows cite this witness
(`two-shared-walls-converging-are-presented-on-one-and-never-parted`,
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`,
`a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`).

- 2026-12-06: reproduced by the PR gate on PR 8486 (`bind/typed-verb-records`, head `7a8fdada3d`, merge ref against main of that day), which edits the test file and so runs it. Same refusal and same receipt (`Uncertified { a: FaceKey(10v1), b: FaceKey(12v1), shared: Vertex(VertexKey(18v1)), arm: Departure }`, candidates 47, discharged 700, refused 1, splits 654). That PR changes no geometry; it changes only how the blend record is read. (BIND implementer)

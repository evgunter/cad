---
id: main-red-a-thin-slabs-end-faces-refuse-at-f64-in-generic-poses-since-pr-8408
kind: issue
title: Main red (slow set): the thin slab's end faces refuse at f64 in its generic poses since PR 8408
status: dispatched
opened: 2026-12-20
priority: P1
branch: embed/thin-slab-trace
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`sweep::all`
`a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose`
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`, the
verdict list near line 296; EMBEDCORNER's row, PR 9513) is red at every
ε row: in the generic poses (turned, a hundred units out, mirrored, at
non-dyadic coordinates) the `(f, h) = (1.002 | 1.1 | 1.5, 1.0)` slabs
refuse at `f64` on the pair `1v1`/`3v1`. First lines:

```
verdicts the slab may not read: [
    "(1.002, 1.0) turned about a generic axis, at f64: Refused 1v1/3v1",
    "(1.002, 1.0) a hundred units out, at f64: Refused 1v1/3v1",
    "(1.002, 1.0) mirrored across a generic plane, at f64: Refused 1v1/3v1",
    "(1.1, 1.0) turned about a generic axis, at f64: Refused 1v1/3v1",
```

EMBEDCORNER's open
`a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks.md`
is the same family of slab and should hear of this; the red itself is
the merge below.

## The merge

**PR 8408 (`embed/near-run`, merge `a2e32723fa`).** Hosted
`probe.yml`, default ε, slow set: green at `770ef2e487` (run
50624783479; only a `[skip ci]` render commit lies between it and the
merge's first parent), red at the merge (run 50623963341), and red at
`38b58a5266` and on main `984fda1259` (run 50615707091). Green at the
row's own merge `2e51a9a516` and at `8e1442706f` and `e60d1d2db0`.

## Reproduce

```
cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'binary_id(sweep::all) & test(a_thin_slabs_end_face_is_read_whole::)'
```

## Also red off the hosted runners (2026-12-20)

BOXFINISH's line-edge lane (PR 9641) read it red in a cloud session
container (plain features, default `ε`): on main `3fff436b67`, the
merge base of that PR's fix pass, and identically on the PR's head
`bae0796c50`. The PR's reviewer read it red the same way with the PR's
change reverted, so the PR does not touch it. The verdicts were the
nine above, every one `Refused 1v1/3v1` at `f64` in a posed copy, and
the as-built slabs read `Embedded`. The command was `cargo nextest run
-p sweep -E 'test(/a_thin_slabs_end_faces_are_read_whole_in_every_pose/)'`.
That lane filed it separately at first, on GREEN's slate, and withdrew
that row as a duplicate of this one.

- 2026-12-21 — **PR 9690 moves three of the nine** (BOXFINISH `boxfinish/boxed-vector-walls`). On its head this row refuses six verdicts, not nine. The three "turned about a generic axis" `f64` verdicts no longer refuse `1v1/3v1`; they read a verdict the list admits. The slabs are extruded along a leaning vector (`frame.transform_vec(v3(eps, 0, h·K·eps))`). That PR builds a vector slab's line walls as the sketch frame turned onto the segment and spun about it by the vector's lean, where they used to be minted from a cross product, so each turned wall moves by rounding. The six "a hundred units out" and "mirrored" verdicts still refuse as above.

- 2026-12-22: a trace lane re-asks it on main and on the heads of PRs 9713 and 9718, whose placement moves this ask's bounds, before any repair. The tier is named if a repair is built. (EMBED orchestrator)

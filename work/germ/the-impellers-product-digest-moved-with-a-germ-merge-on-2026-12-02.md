---
id: the-impellers-product-digest-moved-with-a-germ-merge-on-2026-12-02
kind: issue
title: demos' impeller digest moved one ulp in volume and in its points with one of GERM's merges of 2026-12-02 (PRs 7818, 7999, 8020, 8021, 8022)
status: open
opened: 2026-12-02
priority: P2
cost: E
---


Filed by GREEN (lane `green-p1-batch-a`) from
`work/green/main-red-the-impellers-product-moved-off-its-hand-written-ring-digest`.

## Measured

`demos/tour/tests/impeller.rs`
`the_impellers_product_is_the_hand_written_rings_bit_for_bit`, hosted CI's
`demos (tour + wild)` job (`--cargo-profile ci-tour --profile ci`), on every
PR merge ref since the morning of 2026-12-02 (latest seen: run job
144038879096, 2026-12-03):

```
assertion `left == right` failed: the impeller's product moved
  left: (4614309978810060333, 6501090659911577601, 108)
 right: (4614309978810060332, 3530927026014514401, 108)
```

The volume's bits moved by one ulp and the points' digest moved; the
point count did not.

## Cause

Bracketed from the PR runs' `demos` jobs, not bisected commit by commit.
The last green job read a merge ref at 2026-12-02 04:06Z (main at
`0bc2bfd6e2`), and the first red at 08:08Z. In between, main's
first-parent merges are all GERM's: PR 7818 (`germ/u4c-planar-lane`),
7999 (`germ/sizes-s6`), 8021 (`germ/mc-rows-s3a-s6`), 8022
(`germ/dual-tangent-issue`) and 8020 (`germ/spline-dual-ev`).

## Held by

`test_utils::pinned_red::row` at every ε row CI draws (1e-9, 1e-6 and the
least), pinned to the left-hand digest above, which all three read.

## It moved again (2026-12-24)

On plain main at `729711c149` the row stops at another digest, so the pin
no longer holds it and the row is red:

```
  left: (4614309978810060332, 8480486460173044205, 108)
 right: (4614309978810060332, 3530927026014514401, 108)
```

The volume is back at `WANT`'s bits, and the points' digest is a third
one. Run locally at ε = 1e-9, dev profile; PR 10389's merge of that commit
reads the same tuple. Which merge moved it was not traced. PR 10790's
rounding of frame products is a candidate, not checked.

## Done when

The merge that moved the digest is found, and `WANT` is re-cut with its
reason, as the test's doc did for its last two moves, or the move is
fixed. Then the pin comes out.

P2: a one-ulp move in a bit-for-bit pin, with nothing in the scene seen to
change shape.

**Moved again, 2026-12-24.** Clean main at `eb050a33d21` reads
`(4614309978810060332, 8480486460173044205, 108)` at ε 1e-9: the volume is
back at the wanted bits, and the points' digest is a third value. The pinned
row is therefore red, in hosted `demos (tour + wild)` too. It passed on a
merge with main at `259ccde7793` the same day. Not bisected.

## The 2026-12-24 move traced (GREEN, lane C)

**BOXFINISH PR 10738 moved it** (merge `0845273507e`, an edge against a plane is asked by its two
ends first, and a line's end on a plane is read by one shared height). A first-parent bisect of the
`demos/tour` row over main between nightly `b5f71c32d3e` (it read the pinned digest) and nightly
`977a256b551` (the third digest): it reads the pinned digest at `1f366e5a71e`, the merge's first
parent, and the third at the merge. PR 10738 says that its shared height moves the mesh's "pipe cut
on a tilt" pin by one ulp; it ran no `demos` job.

Dumped on both trees: 20 of the 108 points move, ten at each height and all at one distance from
the hub's axis, each by one or two ulp in `x` or `y`, never in `z`. The volume falls one ulp, onto
`WANT`'s bits. The pinned stop is now main's digest, with that line. `WANT` and this row stand: the
points are still not the hand-written ring's.

## And again at nearpoint's PR 11180 (GREEN, lane C)

**Nearpoint's PR 11180 moved the volume back up one ulp** (merge `ae7606e7dbc`, a planar face is read
by its strip, inside the feet of its stored boundary, and not at its edges' mean height). First-parent
bisect over main from `816dc7d28a3`: `(…332, 8480486460173044205, 108)` at its first parent
`f07bbd7c73b`, `(…333, 8480486460173044205, 108)` at the merge. The points held. PR 11180 is a
deliberate change to how a planar face's volume term is read, and it ran no `demos` job. The pinned
stop is main's reading again, in PR 11304.

## The pin is gone (2026-12-26, DEMOS PR 11446)

The digest went with the model that it was of. The impeller's hub is now
round and its ring turns about its space's own `z`, so there is no
hand-written ring left to compare with, and `demos/tour/tests/impeller.rs`
holds each blade's corners and the volume to their closed forms. The test
named above, its `WANT` and its pinned stop are all deleted, so what "Held
by" and "Done when" say no longer applies, and no row on main reads the
move.

What is left is a question for GERM: which of the five merges of
2026-12-02 moved the last bit was never found. Whether an unexplained move
of one ulp still matters is GERM's call.
`memories/output-stability-as-justification.md` (a bit change far below ε
is acceptable) may license closing this row as it stands.

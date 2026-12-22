---
id: a-trimmed-face-under-fine-general-images-costs-a-minute-to-measure
kind: issue
title: A trimmed spline face under two General trim images of some fifty knots costs about seventy seconds to measure
status: closed
opened: 2026-12-15
priority: P2
cost: M
branch: sectarms/image-area-cost
pr: 9425
closed: 2026-12-22
---


The trimmed quadrature lane prices and runs every round of a face per
knot span of each `General` trim image it holds: an image is cut into
blocks at its own knots and at the round's uniform cuts, so a round costs
the more of the two (`OuterRule::round_cost_of`,
`crates/geom-brep/src/props/quad/trimmed.rs:1522`, read by
`trimmed_patch_face_rounds` at `:2198`). Since PR 7537 a carrier's image
on a spline wall is the one image function's
(`crates/geom-brep/src/carrier_image.rs`): cubic at least
(`IMAGE_DEGREE`, `:114`), with a knot more wherever its miss passes a
sixteenth of the band (`IMAGE_MISS`, `:123`). A section across a lofted
wall now takes some fifty interior knots where the old degree-5 image
took no more than its 33 to 257 feet, and a face is measured span by
span.

Measured on PR 7537's head (2026-12-15, the sweep census
`spline_subtract_intersect_census`, the default ε, built as `ci.yml`'s
test job builds it, a shared four-core box at load 10 to 12), with a
temporary counter in `trimmed_patch_face_rounds`:

- the lofted cylinder's results against a brick, a rod or a slab across
  its wall put a three-sided trim loop on its wall with two `General`
  images of 52 to 53 interior knots: about 70 s a face (up to 232 s),
  3407 thread-seconds over 66 faces in the census's first 2400 s;
- main at `b88f36e7e5` measures its trimmed faces (four images of 31
  knots) in 6.6 to 8.8 s each, but refuses those operations outright, so
  it measures 6 such faces in the whole census (45 s).

So the time is not the census's alone: a user who builds one of these
solids and asks for its volume or area pays minutes for one face. The
census rows run in parts for it (`crates/sweep/tests/common/op_census.rs`,
`Rows`).

## Done when

A face under `General` trim images of some fifty knots is measured to
the census's resolution in seconds, not minutes, with the rows that price
the lane (`round_cost_of`'s) moved to what it then costs; or the cost is
measured and argued as what the image's resolution requires, and this
item says so.

## Found

The cost was not the rounds' blocks. It was the area pass. The area pass
(`chord_polygon_area`, `crates/geom-brep/src/props/quad/trimmed.rs`)
read `CHORD_AREA_CELLS²` = 64 × 64 cells for every chord, so a three-sided
loop of some 250 chords read about 500,000 cells on each entry, and
nothing priced it: 8.1 to 8.4 s of a brick face's round 0 at the default
ε. It now reads the region's 64 u cells, and gives each chord its share
of them by its u reach (at least one), about `64·(64k + n)` cells for `k`
loops' `n` chords: 12,032 cells and 0.19 s for the same face. The lane
charges the cells it read to the call's entry (`Run::charge_entry`) at
`w_trimmed_area`, measured per chart degree. Where the share's enclosure
is not the answer (`area_settled`), the pass reads 64 cells a chord, the
old layout, and charges both reads. The share is not the answer where
the extent gate's own decision refuses it, or where its upper bound
passes three times its lower, which would put its middle (the
convergence meter's lever) more than a factor 2 from the area. So the
gate accepts every face the old layout's area accepts, by construction
(PR 9425's review: a rational (2, 1) wall with weights 1 : 7 : 1 along
`u` read `[−0.099, 1.347]` at the share alone, and the gate refused it).
Every census face settles at the share, on the same brackets.

Measured on `sectarms/image-area-cost` against PR 7537's head merged
with main, one box, the same build profile:

- census rows at the default ε: brick o_less_b 91 → 26 s, slab o_less_b
  132 → 55 s; at 1e-6: brick 40 → 12 s, slab 52 → 22 s; every_op is in
  the PR;
- teapot wall 3 at ε 1e-12: `finish` 199 s, which did not end before;
  evaluate 4795 s and volume 1006 s. At the default ε, evaluate takes
  785 s. Evaluate's cost is in limb 3 (`probe_tube_chart` per image
  span), not in the quadrature.

The area items this changes are updated in place:
`work/quad/the-trimmed-lanes-area-rule-reads-a-long-rational-chart-for-a-minute.md`,
`work/quad/a-trimmed-face-windowed-at-a-round-recomputes-its-area-at-that-round.md`
and `work/quad/the-area-pass-never-refines-beside-a-converged-volume.md`.
The pre-check before round 0 is filed apart
(`work/quad/a-faces-round-zero-is-not-priced-before-it-runs.md`), as are
the rectangle lanes' area passes, which are still not counted
(`work/quad/the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend.md`).

## Closed (2026-12-22)


PR 9425's code reached main inside PR 7537 (`15aa795a0c`). "Done when" is
met. The area pass that took the minute reads the region's cells, and the
work it spends is charged to the call's entry; its price rows moved with it
(`the_area_pass_is_charged_to_the_calls_entry`,
`the_area_pass_climbs_only_where_the_share_is_not_the_answer`, both green
at 1e-12 in the 2026-12-22 nightly (run 50980679397, at `3787c9bca9`, after PR 7537)).

A whole census operation, which builds its result and measures every face
of it, now takes about what one face took (70 s, up to 232 s). PR 9425 reports 17 s for the
brick's O∖B and 29 s for the slab's, locally at the default ε, from 91 s
and 132 s. In that nightly the brick's O∖B took 49 s, its B∪O 42 s and
the slab's B∪O 75 s at the default ε. The time of one face alone was not measured again on main.

Still slow, and other rows' work: these operations at 1e-12
(`the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12`), and
a face's first round under an image of many knots
(`a-trimmed-faces-round-cost-does-not-count-its-images-own-knots`).

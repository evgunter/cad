---
id: a-trimmed-face-under-fine-general-images-costs-a-minute-to-measure
kind: issue
title: A trimmed spline face under two General trim images of some fifty knots costs about seventy seconds to measure
status: open
opened: 2026-12-15
priority: P2
cost: M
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

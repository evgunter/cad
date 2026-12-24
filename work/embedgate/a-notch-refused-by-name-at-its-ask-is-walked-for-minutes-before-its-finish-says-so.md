---
id: a-notch-refused-by-name-at-its-ask-is-walked-for-minutes-before-its-finish-says-so
kind: issue
title: The notch 0.3 bands over its plate is refused by name at its first ask, and its finish says so 237 s later
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Found restoring the pins of `topo`'s `revolved_notch_bodies` (2026-12-23,
PR 10266). The finish of the notch whose rim stands 0.3 bands over its
plate, as built, at `f64` and the default ε, refuses
`EmbeddingUncertified` with a `Sliver` that names the two faces and the
edge: `S` against `P`, 9.866e-9 m apart, in the band. It took 237.4 s
(opt-level 1, alone, gate `4fc26d2e47`). The other poses and `Interval`
were not timed.

An ask finds that refusal before the walk begins
(`crate::clearance::part_distance`). It is held while the pairs are walked,
since a proved crossing outranks it. So the time should be the walk's, over
pairs in the band that no depth decides. That split was not measured.

`a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`
(`crates/topo/src/revolved_notch_bodies/rows.rs`) therefore does not ask
the finish of this body, and says so.

## What would settle it

Measure which pairs the time goes on. Then either the walk under a held
refusal gets a smaller budget, since only a crossing can change the answer,
or those pairs are decided sooner. A smaller budget can miss a crossing, and
the body is then told the refusal in its place.

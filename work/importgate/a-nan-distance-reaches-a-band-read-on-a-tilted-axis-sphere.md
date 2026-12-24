---
id: a-nan-distance-reaches-a-band-read-on-a-tilted-axis-sphere
kind: issue
title: an overflowing spline section refuses as a missing construction, not as the file's number that overflows
status: open
opened: 2026-11-25
---


Found by the dual review of `lathe/import-wrap-tip` (PR 7774, R1's
N1). It predates that branch (the reviewer's reading). Not reproduced
in that lane: the reviewer's witness file is not committed.

## What

Importing a sphere whose axis is tilted off the coordinate axes, the
review saw a refusal text of the shape "the distance NaN m (…) lies in
the band the file is read at". A NaN distance reached one of import's
band reads (`interpret::FileBand::read` or a sibling) and was reported
as undecided, where a NaN is no distance at all. A band read must
refuse a non-finite input as the defect it is (fail loud, naming what
produced it), or never be handed one.

## What would close it

The producer of the NaN found (likely a normalization of a vector that
vanishes, or an `acos` of a value a rounding past ±1, on the tilted
chart). Then a row pinning the tilted sphere's import, and the band
reads refusing a non-finite input distinctly.

- 2026-11-25 — witness committed: `crates/step-import/tests/fixtures/wrap-tip-review/hole_on_a_tilted_axis_sphere.step`
  (R = 10 mm, sphere axis (1,1,1)/√3 and reference (1,−1,0)/√2, a cap of
  angular radius 0.5 about +x cut away by a plane; closed form
  4.143631343316944e-6 m³). Both the one-band stack and `lathe/import-wrap-tip`
  refuse it with "entity #133: the distance NaN m (step_built_sense) lies
  in the band …": the NaN reaches the `step_built_sense` read. Pinned red
  at every ε by `crates/step-import/tests/wrap_tip_review_witnesses.rs`,
  `a_hole_on_a_tilted_axis_sphere_imports_at_its_closed_form`.

- 2026-12-23 (PR 10231): **narrowed to the producer.** An interpretation
  refusal whose distance is not finite now says so: the file's numbers are too
  large or too degenerate to measure, with no ε_in or tolerance offered
  (`Refusal::unmeasured`, `crates/step-import/src/interpret.rs`). A box, a
  cylinder and a sphere reach it with an overflowing coordinate
  (`freecad/box_hole.step`, `1.` to `1.E160` at byte 3875, pinned by
  `a_distance_that_overflows_offers_no_epsilon`), and there it is the right
  end. It is the wrong one for the tilted sphere above, whose file is valid:
  the NaN is the import's own arithmetic, the producer is not found, and the
  row stays pinned red on the new words.
- 2026-12-23 (PR 10231's reviewer, N4): the same cause ends as another thing
  where a spline section overflows: "which the kernel does not yet construct",
  with the lane that would build it. 20 of some 12,500 mutants, for example
  `m7-8-cube/m7_8_cube.step` with `0.0` to `1.E160` at byte 3419: "the
  domain's half-extent reads inf". The refusal should name the file's number.
- 2026-12-24 (`exch/printed-on-built`): **the tilted sphere imports**, at its
  closed form. The build offers the surface's generators through each end of a
  wrap edge and keeps those that the printed carrier lies on. At a pole that
  is on the axis only to rounding, a generator had no finite point, and the
  reading of it folded five sampled distances through `f64::max`, which drops
  a NaN: the generator read as held, and its sense was then not a number.
  The reading is now a certified bound, which a NaN never passes. **What is
  left** is the overflowing spline section above (N4 of PR 10231's review).

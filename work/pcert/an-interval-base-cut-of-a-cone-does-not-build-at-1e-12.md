---
id: an-interval-base-cut-of-a-cone-does-not-build-at-1e-12
kind: issue
title: At ε = 1e-12 an Interval cone cut out through its base does not build: the split does not finish, or its mirror image's rows do not complete
status: open
opened: 2026-11-30
priority: P2
cost: M
---



## Finding

From `embed/cone-image` (2026-11-30), on the landing branch at
`66370b338c` with that unit merged, `CAD_TOLERANCE_EPS=1e-12`; not
traced.

The cuts are `BASE_CUT_*` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`: a full
revolve's frustum or whole cone split by a tilted plane that leaves
through the base, the side above kept. At `f64` every one builds and
reads at `1e-12` what it reads at the default `ε`. At `Interval`, at
`1e-12` only (each builds in every pose at `1e-6` and at the default):

- the near-flat frustum `(2.0, 0.5, 0.1)` cut at `(0.05, 0.03, 0.0)`:
  `split` answers `Finish(ResultNotAtRest { side: Above, .. })`, a
  pcurve `Certify` finding `Escalated { check: Envelope, cause:
  Indeterminate { margin: [0, 1.08e-12] } }` at the band
  `{ zero: 1e-12, escalate: 1e-11 }`;
- `(1.9, 0.47, 0.11)` cut at `(0.052, 0.031, 1.0)`: `split` answers
  `Join(Euler(DescriptionUncertified { edge: Minted, error: Escalated {
  check: WitnessMidpoint, cause: Indeterminate { margin: [0, 1.05e-12] } } }))`;
- the mirrored pose of the off-grid near-flat cut and of both upright
  cuts: the mirror image's rows do not complete, the same `Envelope`
  finding (margins to `4.5e-12`); the wall cut's case of this is
  `the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`;
- of those that build, some read `Embedded` and others refuse
  `Uncertified { Departure }` (the turned and far poses of the upright
  cuts on the wall against a plane; the far pose of the off-grid
  near-flat cut on two planes), where the same body holds at `1e-6`.

**Band P2**: interval propagation at a band narrower than the margins'
own width; a valid body the certified scalar cannot build or cannot
certify, no wrong answer.

## Pin

`twin_class` in that file: at `ε` finer than `1e-11` the rows
`a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
and `a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded`
hold an `Interval` leg to "unbuilt, embedded or refused" and say so;
at `1e-11` and coarser an unbuilt twin fails them.
`a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone` holds
each of its `Interval` legs to one reading at `ε` finer than `1e-11`
(`Fine`): as built, turned and far out `Uncertified Departure other x
plane across an edge`, mirrored unbuilt (skipped, printed); at `1e-11`
and coarser every leg `Embedded`.

GREEN's closed rows
`main-red-three-embedding-suite-rows-at-1e-6-and-1e-12-on-2f92f7ad` and
`main-red-the-near-flat-off-grid-cone-cuts-far-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin`
re-pinned `Interval` legs of these cone cuts that moved at 1e-12. They
may share the steep cut's cause, PR 7609's narrower rigid frame (below).
That is unsure: neither was bisected to it here.

## 2026-12-09 — the steep cut's turned leg builds (GREEN `green/cone-rim`)

Since PR 7609 (`onehome/skin-turn`, an `Interval` rigid frame squared
by its centered form) the turned leg of `STEEP_CUT_BELOW` in
`a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone` builds
at 1e-12 and refuses `Departure`, as its legs as built and far out do;
the row is re-pinned so. Its mirrored leg is still unbuilt: the image's
rows refuse the pcurve `Envelope` at `[0, 1.81e-12]`, band
`{ zero: 1e-12, escalate: 1e-11 }` (hosted probe 48257689222 on main
`345203dda5`). The base cuts' legs were not re-measured.

## 2026-12-09 — every leg gathered; what builds at 1e-12 (PR 8806)

PR 8806 replaces `twin_class` with `interval_read` and `moved_legs`:
an unbuilt leg is a reading (`Unbuilt`) held to its pin like any other,
and every leg is gathered before any is asserted. At 1e-12 (hosted
probe 48483333803, PR 8806 on main `d4915d8739`), unbuilt: the
near-flat cone on the grid in every pose; off the grid, beside the wrap
and wrapped, turned (the move's finish) and mirrored (the rows'
`Envelope`); wrapped, far out; the steep cut, mirrored. Every other leg
builds: the upright cones' mirrored legs and both through-base cuts'
legs (`a_cone_cut_out_through_its_base_holds_in_every_placement`) now
build and read `Embedded`.

## 2026-12-23 — a base cut's mirror, and the legs that moved (`pcert/mirrored-images`)

At 1e-12 on main `313224c54e` three rows of these cuts are red against
their pins, and stay red on `pcert/mirrored-images`:

- `a_cone_cut_out_through_its_base_holds_in_every_placement`: the
  mirror of the through-base cut on the grid refuses its rows'
  `Envelope` at `11v5`, hi 1.367e-12 on main and 1.178e-12 on that
  branch. What is left of it is the width of the section's azimuth
  `u0` and of the major direction's radial length. Reading that length
  a second way (`√(1 − (e_u·axis)²)`, the two met) was tried under an
  earlier weight, where it took 1.114e-12 to 1.078e-12: still over the
  band.
- `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`:
  the near-flat, off-grid and wrapped cuts are unbuilt in the legs as
  built and far out, pinned `Embedded` or `Departure`. Their `split`
  itself refuses (hi 1.06e-12 to 3.63e-12). The branch builds the two
  upright cones' mirrors, which main does not.
- `a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`: the
  steep cut is unbuilt as built, far out and turned; `split` refuses.

## 2026-12-29 — the mirrored legs alone are left (EMBEDGATE, PR PRNUM)

At the least ε, 1.37e-12, on main `aae50539f22`: of the seven cuts' twenty-eight
`Interval` legs, the mirrored legs of the near-flat cone, of that cone off the
grid, beside the wrap and wrapped are not built. Every other leg builds and reads
`Embedded`, the steep cut's four among them, so `Fine` has no `Departure`. The
near-flat cone's twin builds as built, and with a ball through its wall at the
rim's corner it reads `Crosses`, as at `f64`.

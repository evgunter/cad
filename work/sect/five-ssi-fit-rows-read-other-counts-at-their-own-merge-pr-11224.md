---
id: five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224
kind: issue
title: Five ssi fit rows read other counts than PR 11224 set for them at its own merge, and two step-import read-backs turned with them
status: closed
opened: 2026-12-30
priority: P2
cost: M
closed: 2026-12-30
---


## What

Five `geom-brep::all` rows that PR 11224 ("A fitted section curve holds only the
spans its branch needs", merge `2db5e2c2fe7`) edited or added read otherwise on
main, at every ε listed. Each passes at `9c814fdcf6d` (the merge before, with only
the STATUS render between) or was absent there, and fails at the merge, bisected
locally over main's merges from the 12-28 nightly. Main `f398916ed7e` reads:

- `m5_pr7_ssi::a_curved_domes_level_loop_certifies_at_every_eps`: at `d = 1`,
  100, 261 and 815 control points at 1e-6, 1e-9 and 1.37e-12, against 111..123,
  266..294 and 942..1042.
- `m5_pr7_ssi::a_curved_domes_oblique_arc_certifies_across_its_inflections`: 35,
  84 and 255, against 43..47, 184..204 and 854..944.
- `m5_pr7_ssi::a_curved_domes_open_arc_certifies_on_few_knots` (added by the PR):
  73 at `d = 2` at every ε, against 75..83.
- `m5_pr7_ssi::the_uncertified_door_refines_until_limbs_1_and_2_pass`: 284 control
  points where the row asserts 183, at every ε.
- `review_m5_pr7b_ssi::deviation2a_the_inflected_walls_fit_deviation_is_measured_without_the_ring`:
  at 1e-9 the fit stands 1.43e-11 m off where the row pins 5.65e-10 (±7%); at
  1.37e-12 the uncertified trace returns `Ok` where the row expects it to refuse
  on the step budget. Passes at 1e-6.

Each still certifies where it asserts a certificate; only the counts and the
deviation moved, mostly downward. The numbers the PR wrote were measured on its
branch, so another merge in the same tree moves them at the merge.

The five are pinned at main's readings, from
`work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.

## Two step-import rows turned at the same merge

Bisected the same way, green at `9c814fdcf6d` and red at `2db5e2c2fe7`:

- `step-import::all a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense`:
  "outside the drum, the arc printed along the azimuth" measures 11.8260081509 mm³
  with a pad of 1.27e-5 mm³ at 1e-9, over the 4e-6 the row allows, against
  11.8260083873; at 1.37e-12, 11.8260083872 with a pad of 1.44e-8 over 5.48e-9.
  The volume is within its pad of the closed form both times; the pad is wider.
- `step-import::all rods_of_nearly_one_radius_read_back::rods_of_nearly_one_radius_read_back`:
  a rod's printed curve is read "past the band", at 1.92e-8 m for 0.499 at 1e-6 and
  2.04e-11 m for 0.4999 at 1e-9.

Both pinned at those ε, citing this row.

## What would close it

Read why the merged tree stores fewer spans (and the uncertified door more points)
than the branch did, and either re-take the rows' counts with that reason or put
the fit back where they say. A fix takes each pin out.

## Closed (2026-12-30, GREEN lane A): a duplicate

The five ssi rows were already held, read in more depth, by
`work/ssi/main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224.md`
(opened 2026-12-28), which this row missed; their pins now cite it. The two
step-import read-backs move to
`work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.

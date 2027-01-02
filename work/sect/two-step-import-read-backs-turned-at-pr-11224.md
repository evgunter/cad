---
id: two-step-import-read-backs-turned-at-pr-11224
kind: issue
title: Two step-import read-backs turned at PR 11224: a section edge's volume pad and a rod's printed curve past the band
status: open
opened: 2026-12-30
priority: P2
cost: M
---


## What

Two `step-import::all` rows pass at `9c814fdcf6d` and fail at PR 11224's merge
(`2db5e2c2fe7`, "A fitted section curve holds only the spans its branch needs"),
with only the STATUS render between, bisected locally by GREEN lane A over main's
merges from the 12-28 nightly `2d867c8eb8d`:

- `a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense`:
  "outside the drum, the arc printed along the azimuth" measures 11.8260081509 mm³
  with a pad of 1.27e-5 mm³ at 1e-9, over the 4e-6 the row allows, against
  11.8260083873; at 1.37e-12, 11.8260083872 with a pad of 1.44e-8 over 5.48e-9.
  The volume is within its pad of the closed form both times; the pad is wider.
- `rods_of_nearly_one_radius_read_back::rods_of_nearly_one_radius_read_back`: a
  rod's printed curve is read "past the band", at 1.92e-8 m for 0.499 at 1e-6 and
  2.04e-11 m for 0.4999 at 1e-9.

Both are pinned at those ε. They were filed first on
`work/sect/five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224.md`,
whose five ssi rows `work/ssi/main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224.md`
already held; that row is closed into the ssi one and this.

## What would close it

Read why the fit's fewer spans widen the section edge's volume pad and move the
rod's printed curve past the band, and either re-take the rows with that reason or
bring the readings back. A fix takes each pin out.

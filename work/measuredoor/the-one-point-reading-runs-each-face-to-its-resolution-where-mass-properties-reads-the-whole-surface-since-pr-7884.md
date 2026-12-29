---
id: the-one-point-reading-runs-each-face-to-its-resolution-where-mass-properties-reads-the-whole-surface-since-pr-7884
kind: issue
title: mass_properties_one_point runs each face to the resolution, where mass_properties reads it over the whole surface, so the two bit-for-bit rows differ since PR 7884
status: open
opened: 2026-12-18
priority: P2
cost: E
---


Found by GREEN lane B (PR 9576) on 2026-12-18, sorting the reds in `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`.

## What

Two rows compare `topo::mass_properties` under `pinned_resolution` with `topo::test_support::mass_properties_one_point` at `pinned_len`, bit for bit, on bodies with no carried region:

- `a_shell_whose_regions_all_lie_near_its_point_reads_as_about_one_point_bit_for_bit` (`crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs:924`, its assertion at :967 in `regions_all_near_their_point_read_as_one_point`, :940).
- `a_region_near_its_shells_point_is_read_about_it_bit_for_bit` (:992, its assertion at :1058 in `a_region_near_its_shells_point_reads_as_one_point`, :1009).

Both have been red at ε 1e-9 and 1e-12 since PR 7884 merged (93f574113e). At its first parent, aca4416afc, every row in the file passes; at its merge they fail (built locally at opt-level 1, as CI). The nightly shows them red from 2026-12-03 on. At 1e-6 both pass. They are pinned red at 1e-9 and 1e-12 (`test_utils::pinned_red::row`) and cite this row.

## Why

PR 7884 made `mass_properties` read the resolution over the whole measured surface (`resolution_walk`, `crates/topo/src/props.rs:689`), so a face stops where the whole surface's enclosure meets `len·A/2`. `mass_properties_one_point` (`crates/topo/src/props.rs:4211`) still runs each face to `len` on its own (`face_flux(.., Some(len))` at :4232, under a `RoundWindow::schedule(KERNEL_QUESTION_WORK)` window). The two readings therefore stop at different rounds: the walk's pad is the wider one (on the region-near body, a pad of 4.25e-6 against the one-point reading's 4.21e-6 at 1e-9, and 1.57e-7 against 5.96e-9 at 1e-12). The difference has nothing to do with carrying. At 1e-6 they agree.

## Fix

Make the one-point reading the whole-surface walk with no region carried: read every face about its shell's reference and stop where the whole surface meets the resolution, as `mass_properties` does, rather than per face. Then lift the two pins. The row's premise, "the one point per shell the walk read before regions", needs the same walk on both sides.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(/bit_for_bit/)'` (the pins then pass; remove them to see the two readings).

## Read 2026-12-26 (nothing run)

Checked still true: `mass_properties_one_point` (`topo/src/props.rs`) runs each
face through `face_flux(.., Some(len))` and folds, with no `resolution_walk`.
What the fix has to get past: `resolution_walk` takes a `SignCertificate`, and
its constructor `at_round_zero` builds `References::of` with the certified lane,
which is what carries regions (`References::points` skips them when the lane is
`None`). So the test door needs a certificate whose round 0 is read under
references built with no lane, while its quadrature lane stays certified.
`SignCertificate::of_runs` takes runs already read, so it is the likely place to
enter; it says "under no question yet", so the spend has to be set as
`at_round_zero` does.

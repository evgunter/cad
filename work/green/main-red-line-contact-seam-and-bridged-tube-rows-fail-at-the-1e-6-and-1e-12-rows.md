---
id: main-red-line-contact-seam-and-bridged-tube-rows-fail-at-the-1e-6-and-1e-12-rows
kind: issue
title: Main red: five line-contact rows in the slow set fail at the 1e-6 or 1e-12 eps row
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Found by BAND's caps lane (`band/contact-caps-one-plane`) running the line-contact files at the extra eps rows locally, on a clean `origin/main` (`2b344d88`) and on the branch alike. All five are in the slow set, so only the nightly runs them at these rows.

**At ε = 1e-12** (two):
- `a_line_contact_band_is_minted_whatever_its_seams::a_seam_at_the_foot_refuses_typed` (`crates/sweep/tests/a_line_contact_band_is_minted_whatever_its_seams.rs:245`, its `expect_err`): the row expects a seam within 1e-9 of the foot to refuse `Foot`, and at this eps a seam 1e-9 off is outside the tolerance and builds.
- `a_line_contact_carves_alike_whatever_its_seams::a_seam_at_a_foot_refuses_typed_and_a_hair_off_it_builds` (`crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs:157`).

**At ε = 1e-6** (five): the two above, plus
- `a_blend_names_a_line_contact_as_its_site::bridged_tubes_build_alike_at_a_tenth_of_a_millimetre` (panics in `line_contact_support::union`, `crates/sweep/tests/line_contact_support.rs:53`, on "rr07 seam at foot+1e-6 … REFUSED … Foot");
- `a_line_contact_carves_alike_whatever_its_seams::the_bridged_tubes_cap_ring_reads_in_every_shape` and `::the_bridged_tubes_cap_ring_reads_at_every_scale` (the same union panic).

**Reading.** At 1e-6 the rows' fixed seam offsets (1e-7, 1e-9, a 1e-6 nudge) fall inside the tolerance, so a seam the row places "a hair off" the foot reads at it and refuses `Foot`, and a union the row expects to build refuses. The offsets are not scaled with ε. At 1e-12 the other way round: a seam the row places "at" the foot (1e-9 off) is clear of a 1e-12 tolerance and builds. Which rows should scale their offsets, and which state a real defect, is not settled here.

Run: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all -E 'test(/a_line_contact|a_blend_names_a_line_contact/)'`.

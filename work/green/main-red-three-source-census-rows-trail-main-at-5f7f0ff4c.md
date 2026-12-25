---
id: main-red-three-source-census-rows-trail-main-at-5f7f0ff4c
kind: issue
title: Main red at 5f7f0ff4c: three slow-set source censuses trail main (the foot-seed scan, the joint-element scan, the face-sense fold census)
status: closed
opened: 2026-12-01
closed: 2026-12-24
priority: P2
---


Found by GERM's S3a lane (PR 7998): hosted `test (kernel)` selected these
slow-set rows because the PR edits files they scan, and each fails the
same way on a clean build of `origin/main` at `5f7f0ff4c`
(`cargo nextest run --profile ci --ignore-default-filter`, default ε),
with a message byte-identical to the branch's. None is in the per-PR
fast set, so the merges that moved them did not run them.

## Measured

- `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
  (`crates/geom/src/curves/on_carrier/rows.rs:605`): the scan finds
  `topo/src/boolean/edge_join.rs` at 2 reads where the list holds 1, and
  five viewer files off the list: `viewer/src/placement.rs` (1),
  `viewer/src/props.rs` (2), `viewer/src/scene.rs` (1),
  `viewer/src/test_support.rs` (1), `viewer/src/widgets.rs` (2). The
  earlier red of this row
  (`main-red-the-foot-seed-source-scan-finds-two-range-readers-off-its-list`,
  closed by PR 7670) listed the range readers; these are new.
- `topo` `pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`
  (`crates/topo/src/pcurves/lift_agreement_rows.rs:437`): the
  constructions of a `JointElement` from a deck count 2 in
  `topo/src/boolean/ops_gate_finding_set_rows.rs` where the list holds 1.
- `topo` `face_normal::tests::no_source_file_folds_the_bit_by_hand`
  (`crates/topo/src/face_normal.rs:1650`): one hand fold under a face's
  sense bit that is no sanctioned scalar,
  `("crates/sweep/src/blend/battery.rs", "axis")`. The open rows on this
  census name `step-import`'s one-record
  (`main-red-face-normals-hand-fold-census-names-step-imports-one-record`,
  `main-red-step-imports-one-record-folds-a-face-sense-by-hand`); this
  site is another.

The same run found three more slow-set rows red on main that open rows
already hold: `geom-brep` `recourse_roster::every_decided_name_is_read`
(nine consts and two forwarders undeclared:
`work/ciw/main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site.md`),
`topo` `the_square_wall_arm_agrees_with_the_traced_section`
(`work/green/main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed.md`;
seeds `0xb101bda468adf213` on main, `0xd22c044702617f1e` on the branch)
and `geom-brep`
`m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
(`work/ssiedge/a-rational-walls-plane-three-eps-off-its-edge-is-red-on-main.md`).

## What a fix has to supply

For each census, either the new sites on its list with the reason each
is a sanctioned read, or the sites rewritten through the door the census
guards; and, as the roster row's open issue already says of its own, a
per-PR run of a census for a PR that edits a file it scans, so the PR
that moves it is the one that goes red.

## The foot-seed scan, greened (2026-12-05)

`green/census-batch` (PR 8381) greened the first census. It was confirmed red on main `05969f23a5` by probe run 47583245121. Each new read is listed with its disposition in `a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`'s `READERS`:

- **The five viewer files** (`placement.rs` 1, `props.rs` 2, `scene.rs` 1, `test_support.rs` 1, `widgets.rs` 2) read `props::FieldNumber::seed`, the text a keyboard edit opens on. That is another type's `seed()`, not a foot's. The reads arrived with PR #7775 (`vgeom/field-seed`); `placement.rs`'s arrived later, with PR #8219 (`doors/place-tool`).
- **`edge_join.rs`** goes from 1 to 2: `walk` seeds each foot from the last one, and its last parameter is the far end's. That is the same uncertified read `work/onehome/a-joins-periodic-far-end-is-read-off-a-foots-uncertified-parameter.md` already holds, now spelled twice on one line. It arrived with PR #7875 (`tang/edge-join-pair-loci`).
- **`span_rows.rs`** goes from 9 to 10: a held-end row's premise, `a_foot_held_at_an_end_reads_the_end_rules_chords`. It arrived with PR #7920 (`splice/one-end-rule`).

The joint-element scan and the face-sense fold census are not touched there.

- 2026-12-17: the joint-element scan is retired by branch `census/chart-branch-markers`: `no_file_outside_the_mint_pins_a_chart_branch` is deleted and `scripts/gates/chart-branch-pins.sh` holds the rule, each mover and maker outside the mint marked at its site; `ops_gate_finding_set_rows.rs`'s second construction carries its marker. The foot-seed scan and the face-sense fold census stand.

**Another site on the face-sense census (ONEROUND, `oneround/no-carrier-edge`,
2026-12-15).** `topo` `face_normal::tests::no_source_file_folds_the_bit_by_hand`
is red on `origin/main` at `a2747c523` (hosted `probe.yml` run 49591309512,
`--ignore-default-filter`, default ε) with one hand fold that is no
sanctioned scalar: `("crates/topo/src/offset_axial.rs", "T::one()")`. The
same run reds `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`
(`transverse_frame_reach_past_tangency` at 4.95e-10), which
`main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`
holds. Both showed in PR 9413's slow set; that PR touches neither file.

**The foot-seed scan is red again (2026-12-23, PR 9962's review).**
`a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound` finds one
`seed()` read in `crates/topo/src/clearance/part_distance.rs` that
`READERS` does not list. That PR touches neither that file nor the list.

## Closed (2026-12-24, tracker clean-up): fixed

The foot-seed census's readers list holds the sites that this row names, the `JointElement` scan is now `scripts/gates/chart-branch-pins.sh`, and the hand-fold census is deleted.

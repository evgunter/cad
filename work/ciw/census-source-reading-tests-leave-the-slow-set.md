---
id: census-source-reading-tests-leave-the-slow-set
kind: unit
title: every source-reading census test becomes a gate or a lint, out of the slow set
status: open
opened: 2026-12-11
priority: P4
cost: M
refs: [8965]
---

From PR 8965 (the census rule: a source-reading check is a gate or a clippy lint, never a slow-set test — the slow set runs a test only on PRs that edit its file, so the PR that adds a site never runs it). Each census test still in `.config/nextest.toml`'s slow set after its table conversion (`certified_endpoint_census`, `bounds_census`, `face_normal`'s fold ban, the recourse rosters, `node_standing`, `review_m1_pr5_internal`, `lift_agreement_rows`, `on_carrier/rows`, `prose_census`, `sym_rule_f_rows`) either goes with its type change or moves to `scripts/gates/`.

**An instance on a diff that edits the counted file (BOXFINISH, PR 8532, 2026-12-12).** The slots unit changed `crates/geom-core/src/interval.rs` (`Interval::copysign_kink`) and added a third endpoint read there where the pin counts two; `geom-core`'s `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` pins a count per source FILE, yet the PR gate did not run it because the diff spells neither the test's name nor edits its file. Hosted CI went green with the census red; a reviewer found it by running the row. A per-file pin is not selected by a diff that edits that file: the selection the gate needs keys on the files a census counts, not on the census's own file.
- 2026-12-17: `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these` leaves the slow set for the gate `scripts/gates/copysign-mint-sites.sh` (branch `census/copysign-markers`).
- 2026-12-17: `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch` leaves the slow set by branch `census/chart-branch-markers`: the test and its two lists are deleted, and `scripts/gates/chart-branch-pins.sh` reads each mover and `JointElement` construction outside the mint against its `// chart-branch: mover|maker — WHY` marker; a construction in `decision.rs` outside `decide_joint` still reds.
- 2026-12-17: `face_normal::tests::no_source_file_folds_the_bit_by_hand` leaves the slow set with its type change (PR 9469, `geom_brep::FaceSense`): the test and its scanner are deleted.
- 2026-12-17: the nine recourse rosters (`crates/*/tests/recourse_roster.rs`, on `test_utils::source`) are not ported to gates: `census-decided-names-are-a-closed-type` deletes each crate's roster in that crate's last conversion PR, and `test_utils::source::{predicate_census, roster_violations, NameCarrier, …}` at its close-out. Its step 1 (PR 9460) deleted `test-utils/tests/predicate_name_coverage.rs`.
- 2026-12-17: `node_badges::{a_failures_words_have_one_drawer, every_select_in_the_viewer_is_a_pick_and_every_link_follows, every_sentence_the_viewer_speaks_is_said_by_its_document}` (slow set) and `every_standing_door_in_the_viewer_reads_the_trees_answer` leave for `scripts/gates/viewer-rosters.sh` (branch `census/viewer-rosters`).
- 2026-12-17: `pcurves::staleness_posture::every_mutation_door_declares_its_pcurve_posture` (and its fast-set siblings `every_ring_promotion_door_declares_its_posture` and `review_m1_pr5_internal::the_two_door_tables_cover_the_same_surface`) leave for `scripts/gates/mutation-doors.sh` (branch `census/staleness-posture`).
- 2026-12-17: `review_m1_pr5_internal::every_public_mutation_path_preserves_tier1` leaves for `scripts/gates/mutation-doors.sh` (branch `census/tier1-allowed`).
- 2026-12-17: `bounds_census` leaves the slow set by branch `census/sole-bounds-markers`: the test is deleted and its walk is `scripts/gates/sole-bounds.sh`.
- 2026-12-17: `node_standing::every_node_result_reader_goes_through_usable_or_is_listed` leaves the slow set by deletion (branch `ciw/node-standing-is-a-type`): `NodeResult` is private to `editor_core::eval`, so the compiler refuses the read it counted.
- 2026-12-17: pncad's `every_document_layer_root_export_is_carried_or_listed` and `every_profile_layer_root_export_is_carried_or_listed`, two cargo tests that read another crate's files, leave for the gate `scripts/gates/facade-carries-every-root-export.sh` (branch `ciw/pncad-not-carried-is-the-root`).
- 2026-12-17: `prose_census`'s four slow-set rows leave with the file (branch `ciw/prose-no-debug`, PR 9505 point 2): `crates/pncad-py/src/prose_census.rs` is deleted and `scripts/gates/prose-no-debug.sh` holds the rule whole, no renderer formats with `Debug`, plus the census's check of pncad-py raise sites.
- 2026-12-19: another instance, found by PR 9104's review (`boxfinish/two-doors` at `48c54bb062`). `geom-core::all enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster` is a slow-set source census (`.config/nextest.toml:1725`). It reads every file that spells `Encloses`.
  - The PR added a second public `Encloses` (the inclusion's target, `geom_core::lift`). It also named that trait in `scalar_map.rs`, which carries the `holds_no_scalar!` macro's `impl HoldsNoScalar for $t`. So the census read "a spelling that hides an implementor" and went red.
  - The hosted run never ran it: the diff edited the sources it reads, not its test file.
  - Fixed on the PR by renaming the inclusion's trait (`lift::InclusionTarget`), so the crate holds one trait per name.
  - Not yet ported to a gate.
- 2026-12-17: geom-core's `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` leaves the slow set by branch `ciw/decided-geom-core-names`: the roster is deleted, since geom-core's names are its closed decision enums (PR 9460's step 2).
- 2026-12-17: step-import's `recourse_roster::every_decided_name_is_read` leaves the slow set by branch `ciw/decided-step-import`: the roster is deleted, since step-import's names are its closed decision enums (PR 9460's step 2).
- 2026-12-22: `certified_endpoint_census` leaves the slow set by branch `certread/ends-final`: the test is deleted, since `Bounds::ends` asks at every read and the one read that does not is a listed clippy door.
- 2026-12-22: profile's and editor-core's `recourse_roster` rows leave the slow set by branch `ciw/decided-profile`: both rosters are deleted, since those crates' names are closed decision enums (PR 9460's step 2).
- 2026-12-22: sweep's three `recourse_roster` rows leave the slow set by branch `ciw/decided-sweep`: the roster is deleted, since sweep's names are closed decision enums (PR 9460's step 2).
- 2026-12-22: geom-brep's `recourse_roster::every_decided_name_is_read` and `curve_face::rows::every_door_name_carries_a_listed_prefix` leave the slow set by branch `ciw/decided-geom-brep`: both are deleted, since geom-brep's names are closed decision enums (PR 9460's step 2).
- 2026-12-23: topo's `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` leaves the slow set by branch `ciw/decided-topo`: the roster is deleted, since topo's names are closed decision enums (PR 9460's step 2). It was the last of the nine.

//! Aggregated integration-test binary for `viewer`.
//!
//! Every `tests/*.rs` suite is included here VERBATIM via `#[path]`, so
//! this one binary stands in for one test target per suite.
//! The suite count is deliberately NOT restated in prose here:
//! `every_suite_file_is_aggregated` below checks this file against the
//! directory on every run, and a number written out beside it is a
//! second, unchecked copy of a set the compiler already knows.
//!
//! Each suite keeps its own `//!` docs and its inner attributes
//! (`#![cfg(feature = "probe")]` and friends work as module-level
//! attributes). What it does NOT keep is a `mod <helper>;` line of its
//! own: the shared helper trees are declared once, below, as modules of
//! THIS root, and a suite that wants one says `use crate::<helper>;`.
//! One declaration means one parse, one resolve, one type-check and one
//! codegen of that helper per binary instead of one per including suite.
//!
//! What that gives up: a suite file is no longer compilable as its own
//! crate root, because `crate::` now names this binary. Nothing in the
//! tree compiles them that way — `autotests = false` plus the guard below
//! make this file the only root — but it was true before and is not now.
//!
//! WHY ONE BINARY: on the CI runner (2 vCPU) the per-binary codegen+link
//! constant dominated the workspace build job — the suites are small, so
//! that constant was the bill. The figures are deliberately NOT restated
//! here: they were measured once, nothing in the repo re-takes them, and
//! the LINK/DEBUGINFO note in .github/workflows/ci.yml is the one place
//! that carries them with their date, their provenance run and the record
//! of what has since changed.
//!
//! ADDING A SUITE: drop the file in `tests/` AND add a `#[path]` line
//! below. `autotests = false` in Cargo.toml means a file that is not
//! listed here does not compile and does not run — `every_suite_file_is_
//! aggregated` below fails loudly if you forget.
//!
//! Test IDs gain a module prefix (`export::round_trip` rather than
//! `round_trip`, under binary `all` rather than binary `export`); the set
//! of tests is otherwise identical.

// The shared helper trees, declared ONCE for the whole binary. This file
// is the crate root, so a plain `mod` resolves against `tests/` —
// `tests/common/mod.rs` — and every consumer
// reaches that one instance through `use crate::<helper>;`.
//
// NO `#[path]` ON THESE, deliberately: a path attribute in this file is
// the aggregation guard's census of SUITE files
// (`every_suite_file_is_aggregated` counts them against the directory
// walk), and a helper module directory is not a suite. `mod` without the
// attribute is also what `test_utils::source::suite_files` assumes when
// it skips a directory carrying a `mod.rs`.
//
// There is no `#![allow(clippy::duplicate_mod)]` here because no file is
// loaded twice any more; if one ever is, the lint is meant to fire.
mod common;
// `editor-core`'s corpus test tree and the fixture helpers it names,
// reached through the `corpus` and `fixture` symlinks beside this file
// (the corpus reads its committed tour document relative to THIS
// crate's manifest, which is what the links are for). Helper trees
// like `common`: plain `mod`, no `#[path]`, so the aggregation census
// below does not count them as suites. Each carries its own inner
// `allow`s for the items this binary does not reach.
mod corpus;
mod fixture;

#[path = "a_drag_is_drawn.rs"]
mod a_drag_is_drawn;
#[path = "an_imported_body_is_shown.rs"]
mod an_imported_body_is_shown;
#[path = "assembly_display.rs"]
mod assembly_display;
#[path = "assembly_walk.rs"]
mod assembly_walk;
#[path = "assertion_tool.rs"]
mod assertion_tool;
#[path = "blend_authoring.rs"]
mod blend_authoring;
#[cfg(feature = "app")]
#[path = "blend_remedy.rs"]
mod blend_remedy;
#[path = "bundle_editor.rs"]
mod bundle_editor;
#[path = "camera_ops.rs"]
mod camera_ops;
#[path = "cascade_delete.rs"]
mod cascade_delete;
#[path = "certify_reads.rs"]
mod certify_reads;
#[path = "certify_reads_review.rs"]
mod certify_reads_review;
#[path = "checks_at_rest.rs"]
mod checks_at_rest;
#[path = "chrome_labels.rs"]
mod chrome_labels;
#[path = "clearance_consumer.rs"]
mod clearance_consumer;
#[path = "combine_offers.rs"]
mod combine_offers;
#[path = "combine_ops.rs"]
mod combine_ops;
#[path = "controls_guide.rs"]
mod controls_guide;
#[path = "creation_ops.rs"]
mod creation_ops;
#[path = "datum_authoring.rs"]
mod datum_authoring;
#[path = "datum_review_a.rs"]
mod datum_review_a;
#[path = "datum_review_b.rs"]
mod datum_review_b;
#[path = "debug_dumps.rs"]
mod debug_dumps;
#[path = "display_budget.rs"]
mod display_budget;
#[path = "doc_io.rs"]
mod doc_io;
#[path = "door_at_rest.rs"]
mod door_at_rest;
#[path = "draft_tool.rs"]
mod draft_tool;
#[path = "drawn_on_face.rs"]
mod drawn_on_face;
#[path = "drive.rs"]
mod drive;
#[path = "dropped_files.rs"]
mod dropped_files;
#[path = "each_member.rs"]
mod each_member;
#[path = "easy_said.rs"]
mod easy_said;
#[path = "edge_pick.rs"]
mod edge_pick;
#[path = "edit_maintenance.rs"]
mod edit_maintenance;
#[path = "error_display.rs"]
mod error_display;
#[path = "eval_seam.rs"]
mod eval_seam;
#[path = "face_offset.rs"]
mod face_offset;
#[path = "finer_mate.rs"]
mod finer_mate;
#[path = "flag_and_pivot.rs"]
mod flag_and_pivot;
#[path = "focus_highlight.rs"]
mod focus_highlight;
#[path = "frame_policy.rs"]
mod frame_policy;
#[path = "frame_steps.rs"]
mod frame_steps;
#[path = "free_move_box.rs"]
mod free_move_box;
#[path = "gesture_placements.rs"]
mod gesture_placements;
#[path = "gesture_table.rs"]
mod gesture_table;
#[path = "group_pick.rs"]
mod group_pick;
#[path = "group_pick_review.rs"]
mod group_pick_review;
#[path = "gui_variables.rs"]
mod gui_variables;
#[path = "index_memo.rs"]
mod index_memo;
#[path = "input_mapping.rs"]
mod input_mapping;
#[path = "instance_authoring.rs"]
mod instance_authoring;
#[path = "keyboard_fields.rs"]
mod keyboard_fields;
#[path = "keyboard_menu.rs"]
mod keyboard_menu;
#[path = "landing_gathers.rs"]
mod landing_gathers;
#[path = "lands_unplaced.rs"]
mod lands_unplaced;
#[path = "leaning_extrude.rs"]
mod leaning_extrude;
#[path = "leaving.rs"]
mod leaving;
#[path = "leaving_review.rs"]
mod leaving_review;
#[path = "lists_keep_their_entries.rs"]
mod lists_keep_their_entries;
#[path = "loft_match_places.rs"]
mod loft_match_places;
#[path = "mate_door_and_badge.rs"]
mod mate_door_and_badge;
#[path = "mate_kinds.rs"]
mod mate_kinds;
#[path = "measure_faces.rs"]
mod measure_faces;
#[path = "mirror_authoring.rs"]
mod mirror_authoring;
#[path = "mould_claims.rs"]
mod mould_claims;
#[path = "named_press.rs"]
mod named_press;
#[path = "named_source.rs"]
mod named_source;
#[path = "narrow_window.rs"]
mod narrow_window;
#[path = "one_mate.rs"]
mod one_mate;
#[path = "pattern_of_a_pattern.rs"]
mod pattern_of_a_pattern;
#[path = "placement_editor.rs"]
mod placement_editor;
#[path = "range_reading.rs"]
mod range_reading;
#[path = "re_pick_holds_its_read.rs"]
mod re_pick_holds_its_read;
#[path = "review_10098.rs"]
mod review_10098;
#[path = "review_10098_reads.rs"]
mod review_10098_reads;
#[path = "review_10145.rs"]
mod review_10145;
#[path = "review_10194.rs"]
mod review_10194;
#[path = "review_10235.rs"]
mod review_10235;
#[path = "review_9783.rs"]
mod review_9783;
#[path = "review_9783_delta.rs"]
mod review_9783_delta;
#[path = "review_bundle_editor_r2.rs"]
mod review_bundle_editor_r2;
#[path = "review_combine_offers.rs"]
mod review_combine_offers;
#[path = "review_intent_e_r1.rs"]
mod review_intent_e_r1;

#[path = "failure_site.rs"]
mod failure_site;
#[path = "moved_copy_pick.rs"]
mod moved_copy_pick;
#[path = "msolve3_placer_refused.rs"]
mod msolve3_placer_refused;
#[path = "msolve5_unplaced_read_badge.rs"]
mod msolve5_unplaced_read_badge;
#[path = "node_badges.rs"]
mod node_badges;
#[path = "node_labels.rs"]
mod node_labels;
#[path = "offers.rs"]
mod offers;
#[path = "one_body_at_a_time.rs"]
mod one_body_at_a_time;
#[path = "one_editor.rs"]
mod one_editor;
#[path = "one_editor_review.rs"]
mod one_editor_review;
#[path = "one_reader_review.rs"]
mod one_reader_review;
#[path = "open_on_selection.rs"]
mod open_on_selection;
#[path = "open_on_selection_review.rs"]
mod open_on_selection_review;
#[path = "open_steps.rs"]
mod open_steps;
#[path = "outline_held.rs"]
mod outline_held;
#[path = "panel_display.rs"]
mod panel_display;
#[path = "panel_edits.rs"]
mod panel_edits;
#[path = "part_product.rs"]
mod part_product;
#[path = "part_product_carried.rs"]
mod part_product_carried;
#[path = "part_product_review.rs"]
mod part_product_review;
#[path = "part_version.rs"]
mod part_version;
#[path = "part_version_review.rs"]
mod part_version_review;
#[path = "path_authoring.rs"]
mod path_authoring;
#[path = "path_steps.rs"]
mod path_steps;
#[path = "pattern_member_pick.rs"]
mod pattern_member_pick;
#[path = "pick3_acceptance.rs"]
mod pick3_acceptance;
#[path = "pick_windows.rs"]
mod pick_windows;
#[path = "picture_draws_bodies.rs"]
mod picture_draws_bodies;
#[path = "place_live.rs"]
mod place_live;
#[path = "placement_target.rs"]
mod placement_target;
#[path = "prefs.rs"]
mod prefs;
#[path = "probe_6356.rs"]
mod probe_6356;
#[path = "product_door.rs"]
mod product_door;
#[path = "product_door_words.rs"]
mod product_door_words;
#[path = "product_group.rs"]
mod product_group;
#[path = "profile_draw.rs"]
mod profile_draw;
#[path = "profile_edit.rs"]
mod profile_edit;
#[path = "recipe_graph.rs"]
mod recipe_graph;
#[path = "refusal_concision_edits.rs"]
mod refusal_concision_edits;
#[path = "requirement_broken.rs"]
mod requirement_broken;
#[path = "requirement_broken_review.rs"]
mod requirement_broken_review;
#[path = "review_10080.rs"]
mod review_10080;
#[path = "review_10160_viewer.rs"]
mod review_10160_viewer;
#[path = "review_11044.rs"]
mod review_11044;
#[path = "review_6302.rs"]
mod review_6302;
#[path = "review_9792.rs"]
mod review_9792;
#[path = "review_9997.rs"]
mod review_9997;
#[path = "review_bundle_r1.rs"]
mod review_bundle_r1;
#[path = "review_denotes_body.rs"]
mod review_denotes_body;
#[path = "review_gui0_r1.rs"]
mod review_gui0_r1;
#[path = "review_gui0_r2.rs"]
mod review_gui0_r2;
#[path = "review_gui2_r1.rs"]
mod review_gui2_r1;
#[path = "review_gui2_r2.rs"]
mod review_gui2_r2;
#[path = "review_gui3_r1.rs"]
mod review_gui3_r1;
#[path = "review_gui3_r2.rs"]
mod review_gui3_r2;
#[path = "review_gui4_r1.rs"]
mod review_gui4_r1;
#[path = "review_gui4_r2.rs"]
mod review_gui4_r2;
#[path = "review_m10_1_r1.rs"]
mod review_m10_1_r1;
#[path = "review_named_press.rs"]
mod review_named_press;
#[path = "review_narrow_window.rs"]
mod review_narrow_window;
#[path = "review_recheck_6300.rs"]
mod review_recheck_6300;
#[path = "review_space_said.rs"]
mod review_space_said;
#[path = "review_subtract_tool_seat.rs"]
mod review_subtract_tool_seat;
#[path = "rows_in_lists.rs"]
mod rows_in_lists;
#[path = "rv_matehead_probes.rs"]
mod rv_matehead_probes;
#[path = "save_and_fork_doors.rs"]
mod save_and_fork_doors;
#[path = "saved_layout.rs"]
mod saved_layout;
#[path = "scene_build.rs"]
mod scene_build;
#[path = "screen_view.rs"]
mod screen_view;
#[path = "select_pick.rs"]
mod select_pick;
#[cfg(feature = "app")]
#[path = "shortcuts.rs"]
mod shortcuts;
#[cfg(feature = "app")]
#[path = "shortcuts_review.rs"]
mod shortcuts_review;
#[path = "split_of_a_family.rs"]
mod split_of_a_family;
#[path = "stand_ins.rs"]
mod stand_ins;
#[path = "story_assembly.rs"]
mod story_assembly;
#[path = "story_authoring.rs"]
mod story_authoring;
#[path = "story_parametric.rs"]
mod story_parametric;
#[path = "subtract_tool_seat.rs"]
mod subtract_tool_seat;
#[path = "sweep_authoring.rs"]
mod sweep_authoring;
#[path = "takeovers.rs"]
mod takeovers;
#[path = "theme.rs"]
mod theme;
#[path = "trials.rs"]
mod trials;
#[path = "undo_tree.rs"]
mod undo_tree;
#[path = "variable_offer.rs"]
mod variable_offer;
#[path = "view_toggles.rs"]
mod view_toggles;
#[path = "web_files.rs"]
mod web_files;
#[path = "web_files_review.rs"]
mod web_files_review;
#[path = "whole_rim_pick.rs"]
mod whole_rim_pick;

test_utils::every_suite_file_is_aggregated!();
#[path = "review_10254.rs"]
mod review_10254;
#[path = "review_10401.rs"]
mod review_10401;
#[path = "review_10479.rs"]
mod review_10479;
#[path = "source_readers.rs"]
mod source_readers;
#[path = "spaces.rs"]
mod spaces;
#[path = "spaces_review.rs"]
mod spaces_review;

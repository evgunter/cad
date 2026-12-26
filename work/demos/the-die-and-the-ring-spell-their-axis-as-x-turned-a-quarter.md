---
id: the-die-and-the-ring-spell-their-axis-as-x-turned-a-quarter
kind: issue
title: The composed die and the ring write their revolve's axis as x turned a quarter, and saying y moves the committed copies of both documents
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`demos/tour/src/diefillet.rs`, `pipped_node`, turns the pip's meridian
about `SketchAxis::X` moved by `turn_over(4)`, and
`demos/tour/src/ring.rs`, `document`, turns its section about the same.
The axis meant is `SketchAxis::Y`, unmoved, which is what the teapot
says. Both documents have a copy under `crates/`.

**The die.** The scene's document is also the kernel's corpus file
`crates/editor-core/tests/corpus/tour/die_composed_tour.pncad`, which the
nightly holds to what `die-corpus` writes. The axis is in the revolve's
minted id, so the change regenerates the file and moves the pins that
digest its names: `perf2_name_keying_differential.rs`,
`lib_g16_corpus_name_digests.rs`, `intent_s2_c_world.rs`, and perhaps the
placements' bits in `edit_placement_corpus_bits.rs` (all in
`crates/editor-core/tests/`). That is from reading, not run.

**The ring.** `crates/viewer/tests/gallery_ring.pncad` is the `gallery`
mode's output, committed verbatim (`crates/viewer/tests/doc_io.rs`,
`crates/viewer/tests/common/mod.rs`), and nothing compares it with what
the mode writes now. The change regenerates it. It is read by the
viewer's suites `doc_io`, `creation_ops`, `display_budget`, `index_memo`,
`undo_tree`, `narrow_window`, `web_files`, `web_files_review`,
`review_gui2_r1`, `review_gui2_r2` and `common/corpus_pick`, and by
editor-core's `intent_s2_a_outputs`, `intent_s2_b_reads`,
`intent_s2_c_world`, `msolve6_part_extent` and
`p2_gauge_offsets_and_spaces`.

Each is worth doing with the next change that regenerates its file.

---
id: the-die-spells-its-pole-axis-as-x-turned-a-quarter
kind: issue
title: The composed die writes its pip's pole axis as x turned a quarter, and saying y moves the corpus file and its pins
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`demos/tour/src/diefillet.rs`, `pipped_node`, turns the pip's meridian
about `SketchAxis::X` moved by `turn_over(4)`. The axis meant is
`SketchAxis::Y`, unmoved, which is what the ring and the teapot say.

The scene's document is also the kernel's corpus file
`crates/editor-core/tests/corpus/tour/die_composed_tour.pncad`, which the
nightly holds to what `die-corpus` writes. The axis is in the revolve's
minted id, so the change regenerates the file and moves the pins that
digest its names: `perf2_name_keying_differential.rs`,
`lib_g16_corpus_name_digests.rs`, `intent_s2_c_world.rs`, and perhaps the
placements' bits in `edit_placement_corpus_bits.rs` (all in
`crates/editor-core/tests/`). That is from reading, not run. It is worth
doing with the next change that regenerates the file.

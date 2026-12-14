---
id: main-red-the-corpus-readers-left-red-by-path-sweeps
kind: issue
title: the corpus readers are red on main since path_sweeps joined the registry (PRs 8566 + 8577)
status: review
opened: 2026-12-10
priority: P2
cost: E
branch: green/path-sweeps-corpus-rebless
pr: 8879
refs: [8566, 8577, main-red-the-interval-corpus-pin-moved-again-by-fbb76b1f]
---


PYDOOR's `node-sweep-evaluates-along-its-path` (PR 8577, merge `9d479e7bc7`) registered the corpus document `path_sweeps` (`crates/editor-core/tests/corpus/mod.rs`, `documents`). `9889174790` re-pinned three readers (`blend5_r1_probes`, `blend5_r2_probes`, `lib_g16_corpus_name_digests`) and left the rest red. Seen on the nightlies of 12-07 (47756289266, at the default ε, 1e-6 and 1e-12) and 12-10 (48479865826, rebuild latency and k-lint dev-probe):

- `m4_pr8_latency.rs` `rebuild_latency_table` and `rebuild_latency_manifest_pins_the_corpus_structure`: "the committed manifest has no row for [\"path_sweeps\"]";
- `corpus_finish_count.rs` `the_corpus_runs_its_pinned_count_of_finishes`: 394 against 391, `("path_sweeps", 3)` the difference;
- `intent_s2_c_world.rs` `the_migrated_world_is_the_pre_c_product`: 40 documents against 39 records;
- `perf2_name_keying_differential.rs`, `name_words_corpus.rs`, `lib_g16_corpus_name_digests.rs`, and `m10_p_fence.rs`'s two id-masked digests: moved (attribution below).

Attribution: probe 48501933796 on main with this PR, against 48501957620 on main with `path_sweeps` removed from the registry. Re-blessed as fully explained: the manifest row (nodes 9, cone 3), the finish count (394), the PRE_C row and the f64 id-masked fence (which holds its old pin without `path_sweeps`). The rest move without `path_sweeps` too, so each is pinned at main's value unjudged, on its own row:
- perf2, edit_placement and name_words: `main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd`
- lib_g16's `declared_tangency`: `main-red-declared-tangencys-name-table-moved-on-12-06`
- the Interval fence: `main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved`

(Filed and greened by the GREEN path-sweeps lane.)

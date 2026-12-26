---
id: main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling
kind: issue
title: Eight copysign mint sites are marked `owed`: the nominal census is not re-asked with them
status: open
opened: 2026-11-23
priority: P4
cost: M
---


`geom-core/tests/sym_rule_f_rows.rs:722`,
`sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`,
reds at the default ε on `boxfinish/decide-path-check` after its merge of
`origin/main` at `6c5ea3ec`. The census reads two files its table does
not hold: `crates/geom-brep/src/pair_section/cones.rs: 1` (`:480`,
`.copysign(s2)`) and `crates/geom-brep/src/pair_section/ruling.rs: 2`.
Both files are main's alone (last touched by sectcone, `0abb13c0`,
`c5887e48`); the branch edits neither, nor the census beyond `.value()`
spellings. The row's message names the recourse: re-ask
`m10_10_evidence_interval`'s `sym12_the_copysign_census_at_the_nominal`
on the measured documents, then move the table and `manifest.rs`'s
header list together.

2026-12-07: PR 8613's head 4feb5ab8522, which merged main at 1ef08dbb58 (its merge 48f19f2494), reads `crates/geom-brep/src/intersect.rs: 3` where the table holds 1, beside `pair_section/cones.rs: 1` and `pair_section/ruling.rs: 2`.

2026-12-10: still red on main at `2822054241` (hosted probe run 48671491016), and on PR 8931 (run 48667082097), which picks the row up through a prose edit to `sym_rule_f_rows.rs`. Beside `intersect.rs: 3`, `pair_section/cones.rs: 1` and `pair_section/ruling.rs: 2`, the tree now reads `sweep/src/blend/arms.rs: 3` against the table's 5. Since the table last moved (`8c9a5622a8`), `-G'\.(copysign|unit_sign)\('` names `c29a277f0a` (intersect.rs), `10f4d7fed4`/`16a6d378dc`/`0abb13c02e` (cones.rs, ruling.rs), and `551b550251`/`b821876fb1`/`2f80ce79f5` (arms.rs).

2026-12-17: the census row is gone (branch `census/copysign-markers`): each mint site carries `// copysign-mint: asked|owed — WHY`, held by `scripts/gates/copysign-mint-sites.sh`, so main is no longer red here. The eight sites that arrived since the table last moved are marked `owed` citing this row: `intersect.rs` ×4, `pair_section/cones.rs`, `pair_section/ruling.rs` ×2 and `topo/src/boolean/join.rs`'s cone apex plane. What remains is the re-ask: run `m10_10_evidence_interval`'s `sym12_the_copysign_census_at_the_nominal` with them in the tree and turn each marker to `asked`. `arms.rs`'s two gone sites and `profile/src/sugar.rs`'s went with their code.

2026-12-24 (tracker clean-up): banded P4. Main is not red on this; the eight `copysign-mint: owed` markers are all that is left.

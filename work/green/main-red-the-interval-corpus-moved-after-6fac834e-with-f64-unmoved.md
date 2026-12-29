---
id: main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved
kind: issue
title: m10_p_fence's Interval corpus digest moved after 6fac834e while the f64 one did not, pinned unjudged
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [8879, main-red-the-corpus-readers-left-red-by-path-sweeps]
---

`m10_p_fence.rs` `the_interval_corpus_holds_sectcones_move_unjudged` was last re-taken in `6fac834e0b` (2026-12-04) at `(0x5ebc_2745_350b_a749, 0x2229_cca4_662d_75b5)`. It reads `(0x22ec_f6e0_b1fd_24c8, 0x7bf3_bc5a_a290_b544)` on main: nightly 47756289266 at `059359cd12`, the k-lint dev-probe job of 48479865826, and probe 48501933796. With `path_sweeps` out of the registry it still moves, to `(12280836495988171749, 9386679260158951185)` (probe 48501957620), so part of the move is not path_sweeps's. The f64 id-masked digest does not move without path_sweeps, so the cause moved `Interval` enclosures or outcomes and left f64 alone. That is the shape of SECTCONE's and GERM U4c's earlier moves, which this pin holds.

PR 8879 pins main's value unjudged and cites this row. Bisect from `6fac834e0b`'s merge to main up to `059359cd12`, name the merge, and have its owner judge whether every moved enclosure sits inside the one it had. Reproduce with `cargo nextest run -p editor-core --ignore-default-filter -E 'test(=m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged)'` (about 20 s on hosted).

Supersedes `main-red-the-interval-corpus-pin-moved-again-by-fbb76b1f`, whose move was re-taken three times since.

Filed by the GREEN path-sweeps lane.

**2026-12-27: red again (measured, default ε, slow set).** It reads
`(0x3f81_dd3a_9eb1_ab18, 0x467c_8a9d_e165_a3f4)` on main at `507825081ea`. The row passed
on main at `06f873f8877`, so a merge between the two moved it. Which one, and which documents moved, was not
looked for. PR 11227's branch reads the same value.

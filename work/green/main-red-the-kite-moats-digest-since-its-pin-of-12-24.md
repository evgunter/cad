---
id: main-red-the-kite-moats-digest-since-its-pin-of-12-24
kind: issue
title: Main red: the kite moat's evaluation digest is off the pin it was given on 2026-12-24
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Found by LOFTMATCH (PR 10979), on its base `badbd17afa`, where it was run
alone at the default eps.

`editor-core::all split_pinch_keeps::the_kite_moats_subtract_names_its_edges_where_its_result_stands`
reads 426598058748309287 against the pin 13253610302128117418
(`0xb7ee_4859_61cd_d6aa`), which `3b5b31833d` wrote on 2026-12-24. The
cause is not traced. The branch reads the same value as its base.

**Bracket.** It passes on main at `3335d8fe489` (PR 10779's merge, 2026-12-24
21:41Z), and `badbd17afa` is red. What moved it merged between those two.
(REACHHOLD, 2026-12-25; run locally at the default ε, `opt-level` 1.)

## 2026-12-26: moved again, with a second row (GREEN, lane C)

PERF PR 10961 re-pinned the digest at `0x0797_f90f_b242_e5c3` for its own move. On main
`9e4c0fc6a0e` (default ε, local) it reads `10052852383807966776`, and
`split_pinch_keeps::the_kite_moats_cuts_name_alike_placed_and_moved` (`split_pinch_keeps.rs:1693`)
is red beside it: the pocket's cut and the moat's name 4 faces, two each of nodes 120 and 122,
where it wants 2. Not bisected.

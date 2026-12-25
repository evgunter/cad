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

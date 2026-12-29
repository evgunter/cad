---
id: main-red-the-kite-moats-digest-since-its-pin-of-12-24
kind: issue
title: Main red: the kite moat's evaluation digest is off the pin it was given on 2026-12-24
status: closed
closed: 2026-12-26
pr: 11304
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

## 2026-12-26: moved again (GREEN, lane C)

PERF PR 10961 re-pinned the digest at `0x0797_f90f_b242_e5c3` for its own move. On main
`9e4c0fc6a0e` (default ε, local) it reads `10052852383807966776`.

## Closed (GREEN, lane C, PR 11304)

**Two deliberate moves, re-cut at main's reading** (`0x8b82_e7fb_1450_0e38`, the comment on the pin
names both):

- **BOXFINISH PR 10682** (merge `a6d8a9c36aa`, a split pairs its crossings face by face): green at
  its parent `dd770831337`, `426598058748309287` at the merge. It is the merge that moved seat 7's
  and seat 8's split digests, re-cut in PR 11173 after a dump of those documents showed only the
  section curves stated from the plane's other side. This fixture was not dumped.
- **PERF PR 10961** (merge `5cced93e659`, a cut passes on the names of what it keeps, names README
  N1): `426598058748309287` at its first parent `eae56d2bf8a`, `10052852383807966776` at the
  merge. Its own re-pin was taken on a main without PR 10682.

**`the_kite_moats_cuts_name_alike_placed_and_moved` is not red.** It passes alone on main
`571a9897496` and in every nightly since 12-22. The earlier note here that it named four faces
came from running it in one process beside the other kite row: its collector counted that row's
subtracts too.

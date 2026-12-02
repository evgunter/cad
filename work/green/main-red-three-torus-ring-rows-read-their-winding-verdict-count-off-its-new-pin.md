---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-new-pin
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off the pin re-taken on 2026-12-01 (13,007,040 against 10,887,360 and two like it)
status: open
opened: 2026-12-02
priority: P0
cost: E
---


Filed by GERM's S4 lane (PR 8014's fix pass), from a measurement by the
GERM orchestrator's reviewer on clean main `6bc8d9a62`. PR 8014 does not
reach these rows' count.

`topo` `chord_join::torus_ring_rows` (`crates/topo/src/chord_join/torus_ring_rows.rs:352`,
the assertion "twenty times the verdicts the winding records, per run
… a change here moves the K record"): three slow-set rows read their
winding's verdict count off its pin, identically on clean main:

| row | reads | pinned |
|---|---|---|
| `a_torus_ring_run_winds_its_island_as_the_oracle_does` | 13,007,040 | 10,887,360 |
| `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does` | 13,323,840 | 11,096,640 |
| `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does` | 10,333,440 | 8,643,840 |

Reproduce: `cargo nextest run --ignore-default-filter -p topo --lib --all-features -E 'test(/chord_join::torus_ring_rows::/)'`
at the default ε. PR 8014's head with main `2e4f3fdbe` merged reads the same three values.

**Seen before.** The same three rows went red the same way on
2026-12-01, and were re-pinned with a cause:
`work/green/main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-pin.md`
(closed; PR 7543's `conic_harmonic_crest` read, 32 verdicts a run). The
pins have moved since by `8eaf2d4a` ("the K record grows by the decided
mints a path's pieces now make") and `34e40286` (a merge re-taking
main's K-record pins under ONEHOME's `ring-path-frame-cause`). Each row
now reads about 19–20% over its pin, which is more than either earlier
move. Not bisected.

**Owed:** bisect main's first parents from the commit that last pinned
these rows to `6bc8d9a62`, name the merge and the predicate whose count
grew (the earlier row's histogram by predicate is the method), then
re-pin with that account or undo the move. These are slow-set rows in a
file most diffs do not edit, so only the nightly and a PR that edits
the file run them.

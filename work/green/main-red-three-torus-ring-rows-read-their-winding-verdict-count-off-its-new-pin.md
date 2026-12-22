---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-new-pin
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off the pin re-taken on 2026-12-01 (13,007,040 against 10,887,360 and two like it)
status: closed
opened: 2026-12-02
priority: P0
cost: E
closed: 2026-12-03
pr: 8109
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

## Done (2026-12-03, GREEN U24, PR 8109)

**The merge is SPLICE's PR 7920 (`12307984c5`, `splice/one-end-rule`).** Bisected over main's first parents in hosted CI, with a probe that printed the winding's recorded verdicts by predicate. `4fd40b8a69`, `6fe96cb11c` (7998), `f1919f7e27` (8010), `57dabe837d` (7918) and `7693ee98bb` (7920's first parent) read the old pins exactly: 10,887,360, 11,096,640 and 8,643,840. `12307984c5` reads the row's 13,007,040, 13,323,840 and 10,333,440 exactly.

**The cause is one decision added per end-side read.** Between `7693ee98bb` and `12307984c5` the histogram differs in one predicate only. `curve_face_end_run_at` goes from 0 to 105,984 / 111,360 / 84,480 (islands / spiric / crest), which equals each row's `curve_pair_span_end_side` count: 110 to 116 a run. That predicate is `geom_brep::curve_face::carrier_distance::run_within`'s first question, whether the middle of the run's first piece is decided on the surface. The end rule (C5) now asks it of a root beside a span's end. In these rows the answer is no, so the run answers `false` at once and the chord reads as before. Every other predicate's count is unchanged, and every winding and decided path still reads the oracle's.

Re-pinned in twentieths a run: 11,341 → 13,549, 11,559 → 13,879 and 11,255 → 13,455. The comment above the assertion now names the new decision.

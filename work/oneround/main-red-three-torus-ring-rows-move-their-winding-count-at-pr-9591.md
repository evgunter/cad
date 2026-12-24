---
id: main-red-three-torus-ring-rows-move-their-winding-count-at-pr-9591
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off its pin since PR 9591 (14,362,560 against 13,007,040 and two like it)
status: closed
opened: 2026-12-20
priority: P1
branch: oneround/main-reds
closed: 2026-12-22
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

Three slow-set rows of `topo` `chord_join::torus_ring_rows`
(`crates/topo/src/chord_join/torus_ring_rows.rs`, the shared count
assertion near line 373) read their winding's verdict count off its
pin, at the default ε and at 1e-12 alike:

- `a_torus_ring_run_winds_its_island_as_the_oracle_does`: 14,362,560
  against the pinned 13,007,040;
- `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does`:
  14,691,840 against 13,323,840;
- `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does`:
  11,441,280 against 10,333,440.

First lines of the failure:

```
assertion `left == right` failed: twenty times the verdicts the winding records, per run (960 at this band's scales): a change here moves the K record (a path read past a reference's first that decides, a reference more or fewer)
  left: 14362560
 right: 13007040
```

## The merge

**PR 9591 (`oneround/conic-distance-walk`, merge `ab8d774cae`).**
Hosted `probe.yml`, default ε, slow set, the three rows: green at its
first-parent side (`e1534e48d7`, run 50619524851; only a `[skip ci]`
render commit lies between), red at the merge (run 50619531342), and
red at every later first-parent merge probed (`913914ee40`,
`e579735040`, `361a528204`, `6ef00e5afd`, `8e1442706f`, `e60d1d2db0`,
`a2e32723fa`, `38b58a5266`) and on main `984fda1259` (runs
50615713287 at 1e-12, 50615719682 at default). Not bisected inside
the PR. The count is a K record: whether the new count is the conic
distance walk reading the winding's references more often, as
designed, or a regression, is the owner's reading.

## Reproduce

```
cargo nextest run --profile ci -p topo --ignore-default-filter \
  -E 'test(chord_join::torus_ring_rows::)'
```

(`CAD_TOLERANCE_EPS=1e-12` for the 1e-12 row; the numbers are the same.)

- 2026-12-23 — **green on main by PR 9953**, whose end rule asks the span's end first as one question (`curve_face_end_run_off`): the three counts are back at 13,549, 13,879 and 13,455, the numbers before PR 9591. The level walk of PR 9825 leaves them there. (ONEROUND main-reds)

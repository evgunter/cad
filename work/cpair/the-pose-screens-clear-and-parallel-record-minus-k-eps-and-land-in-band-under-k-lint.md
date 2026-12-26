---
id: the-pose-screens-clear-and-parallel-record-minus-k-eps-and-land-in-band-under-k-lint
kind: issue
title: k-lint (dev-probe): curve_pair_pose_clear and _parallel record -Keps plus rounding, so 279 (1e-6) and 318 (1e-9) of them land in band; _tilt records exactly 2Keps
status: open
opened: 2026-11-10
priority: P2
cost: M
refs: [k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs, bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint]
---


Found by INSTR's large-K lint lane (`instr/klint-large-k`), reading the
uncapped split of
`work/instr/k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs.md`.

## What

`scripts/k_probe_sweep.sh`'s dump half on main `9fe94da35` (2026-11-10),
linted by `tools/k-lint` as the nightly does. Three of the pose's
screens (`crates/geom-brep/src/curve_pair/pose.rs`) record margins that
are the band's own escalation, not a distance:

| row | site | recorded \|m\| | outcome |
|---|---|---|---|
| `curve_pair_pose_clear` | `Polish::closest` (~885), `clear − reach` | `Kε − δ` or exactly `Kε` | in band, or negative |
| `curve_pair_pose_parallel` | `route` (~980), `offset − rate·(length/2 + e)` | `Kε − δ`, exactly `Kε`, and `0.342·Kε` on lily_walls | in band, or negative |
| `curve_pair_pose_tilt` | `route` (~987), `tilt` levered by `length + 2e` | exactly `2Kε` | positive |

`δ` is rounding, from 7e-18 m to 6e-17 m. Rule 1 (in band), per ε:

| ε | `_parallel` | `_clear` | shapes |
|---|--:|--:|---|
| 1e-6 | 195 | 84 | demo/lily, demo/lily_walls, demo/projectbox_cutaway, corpus/axis_projection |
| 1e-9 | 234 | 84 | the same, plus corpus/revolves_on_one_axis |
| 1e-12 | 0 | 0 | the lily is not recorded there (pinned stem stop) |

The definite twins at exactly `Kε` and `2Kε` flag rules 2 and 3 at
every row: 623 rows at 1e-6, 584 at 1e-9 and 392 at 1e-12.

**The same sample changes rule from one ε to the next by its last
bits.** `corpus/axis_projection`'s `_parallel` lands in band on 13
rows and definite on 40 at 1e-6. At 1e-9 the split is 40 and 13, and
at 1e-12 all 53 are definite.

## Reading (not yet the owner's)

When the pair's geometric term is zero (no clearance, zero offset, zero
overlap length), each margin is the pad `e = Kε` it subtracts, or the
lever `2e` it reads. A pad of exactly `Kε` puts the recorded margin on
the band's edge, so rounding decides between `indeterminate` and
`negative`. None of the three screens refuses: an undecided `_clear`
goes on to the polish, and an undecided `_parallel` goes on to the gap
and tilt arms. So rule 1 is reading screens that fall through, and
rules 2 and 3 are reading ε-coupled margins. This is the
`bool_pair_gap` shape (`work/instr/bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint.md`),
where the margin is `2(K+2)·ε`.

## Owed

Say whether a screen whose margin is its own pad when the geometry
term is zero should record that margin, and whether the pad belongs at
the band's edge. If the margin is right as recorded, say so on the
`bool_pair_gap` row: these three names then join its rule (4) ruling.
The in-band rows still need an answer here, because rule 1 is not
demotable and no threshold reaches it.

## 2026-12-06: `_parallel`'s margin changed form (PR 8458)

The measurement above is of `9fe94da35` and stands as a record of that
tree. Since PR 8458, `route`'s `curve_pair_pose_parallel` is
`offset − rate·(length/2 + ρ + 2e)`, `ρ` the overlap ends' rounding
charge, and `rate = s` for two lines (not `s/c`) and `|d̂·n̂|` for a line
and a plane. The two-conic plane screen, which recorded under the same
name, now records under `curve_pair_pose_plane_apart`.

- Where the geometric term is zero, the margin is `−2·rate·Kε` (plus
  `rate·ρ`), not `−rate·Kε`.
- Square corners record `−2Kε`, definite, where they recorded `±∞` at
  `f64` and `Invalid` at the box scalars.
- The twins at exactly `Kε` become `2Kε`. `0.342·Kε` on lily_walls
  becomes `0.684·Kε`, still in band. Lines square to a plane leave
  rule 1.
- The pad sits on the band's edge at `rate = ½` (30°), not at 45° (two
  lines) or across 5.8°–89.9° (a line and a plane). A pair meeting with
  a one-point overlap is in band at the parallel row for
  `rate ∈ (1/(2K), ½)`.

The large-K lint is pinned on its exit status, which does not move; its
printed counts do. `_clear` and `_tilt` are untouched. The row's
question (whether a screen whose margin is its own pad should record
it) stays open.

## 2026-12-06: `_clear` leaves an escalation at a square rim corner at the box scalars (BOXFINISH pose-rate review)

`Polish::closest` (`curve_pair/pose.rs`) reads `clear − reach`, where
`reach = (e + h)/|d̂·n̂|` for a line and a conic. It is the same "margin
is its own pad" shape as `_parallel` was, but `reach` also sizes the
polish's window, so the parallel row's pad change does not carry over in
two lines.

**Measured on PR 8458's head**, at a line leaving a circle's rim square
to its plane (`curve_pair::parallel_margin_rows::a_line_square_to_a_conics_plane_reads_its_parallel_margin_alike`'s
pair, the circle's plane tilted (0, 0.6, 0.8)):
- `reach = e` and `clear ≈ 0`, so the margin is `−e`, on the
  escalation edge.
- `curve_pair_pose_clear` escalates at `Interval` and at
  `Sym<Interval>`, not at `f64`. The pose is Generic at all three, and
  the meeting is found.

**On M30's population**, after PR 8458: 5 of the 126 builds whose first
escalation was `curve_pair_pose_parallel` now first-escalate on
`curve_pair_pose_clear`. All 5 also escalated at `f64` already.

The owed answer above (whether a screen whose margin is its own pad
should record it, and whether the pad belongs at the band's edge) now
has this box-lane case beside the k-lint one.

## 2026-12-15: `_clear` reads its floor no less than zero

`Polish::closest` now decides `max(clear − reach, 0)`, a lower bound on a
distance, against the band. That prunes the same windows as before: it is
Positive exactly where `clear − reach` was. Where the clearance is zero
and `reach = e`, it records exactly `0`, Zero, at every scalar. It no
longer records `−Kε` (definite) or `−Kε + δ` (in band). So the
zero-clearance samples this row counted leave rule 1 and the definite
twins. A true gap of less than `e` past the reach is still in band, as
any gap is. This has not been re-measured by a sweep. `_parallel` and `_tilt` are not
changed, so the row's question still stands for them.

- 2026-12-26 (DEMOS) — The `demo/lily_walls` readings here (`0.342·Kε` among them) cannot be read again now: `demo/lily_walls` records nothing while it is pinned, so a zero there is not a fix. See `work/sect/the-recording-scalar-has-no-ssi-lane.md` ("What the pin hides from the k-lint rows").

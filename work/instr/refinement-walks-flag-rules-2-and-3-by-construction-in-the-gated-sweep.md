---
id: refinement-walks-flag-rules-2-and-3-by-construction-in-the-gated-sweep
kind: issue
title: k-lint: three refinement walks on demo/lily_walls record every piece's reach from 4e-5 down to Keps, so they flag rules 2 and 3 by construction (754 at 1e-6, 2118 at 1e-9)
status: open
opened: 2026-11-10
priority: P2
cost: M
design: true
refs: [k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs, lily-walls-curve-walks-decide-24045-margins-in-band-under-k-lint, the-spline-region-carrier-walk-records-in-band-margins-by-construction-under-k-lint]
---


Found by this program's large-K lint lane (`instr/klint-large-k`),
reading the uncapped split of
`k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs`.

## What

The sweep's dump half on main `9fe94da35` (2026-11-10). Three
predicates on `demo/lily_walls` are halving walks that record a sample
at every step:

- `curve_pair_walk_foot_clear` and `curve_pair_walk_foot_piece`
  (`crates/geom-brep/src/curve_pair/walk.rs`, `near_pieces` and
  `stops`);
- `bool_spline_region_carrier` (`crates/topo/src/spline_region.rs`,
  `carrier_walk`).

`_foot_piece`'s in-band rows at 1e-6 are a pure ×2 ladder. Its values
are 5.262e-6 (18 rows), 2.631e-6 (36) and 1.316e-6 (72): each halving
doubles the pieces and halves the reach. Flags that are not rule 1:

| ε | `_foot_clear` | `_foot_piece` | `_carrier` | total | \|m\|/ε |
|---|--:|--:|--:|--:|---|
| 1e-6 | 144 | 72 | 538 | 754 | 10.0 … 38.9 |
| 1e-9 | 882 | 432 | 804 | 2118 | 10.0 … 3.9e4 (1428 under rule 2) |

That is 754 of the 1992 rule-2 and rule-3 flags at 1e-6 (38%), and
2118 of 3341 at 1e-9 (63%).

## Why no threshold fits them

A walk that halves a reach from above 4e-5 m down to the band records a
sample at every scale on the way. So it fills the decades between `Kε`
and the floor however the floor is cut:

- **`BASELINE_FLOOR_MARGIN`.** These rows are where the M7 addendum's
  P0 argument breaks. That argument rests on an empty gap between the
  zero cluster and the definite bottom, and these walks populate the
  gap.
- **Rule (4).** It is a floor at a fixed multiple of ε, and these rows
  reach 3.9e4·ε at 1e-9.
- **The E6 driver's demotion.** `--gate-rule-1-only` exists for a
  population that is refined toward zero by construction, but that
  population rides in a file of its own. These rows sit inside the
  gated demo dump, beside rows that rules 2 and 3 should keep judging.

## The fork

Separating them takes one of these:

- a roster of refinement predicates, judged by rule 1 alone (a
  name-keyed class like rule (4)'s);
- a scene or predicate split of the gated CSV (moving the gate's
  subject matter, which `scripts/k_probe_sweep.sh`'s header calls a
  geometry conversation);
- the kernel recording a walk's stop test some other way (the owners'
  rows in `refs`).

The first two change k-lint's ratified rule shapes, so this goes to
two designers and then Ev. It also waits on the owners' reading: if a
walk's samples turn out to be wrong, there is nothing to rule. The
lily's scenes are not recorded at 1e-12 (the stem's pinned stop), so
the walks' 1e-12 population is unknown.

- 2026-12-26 (DEMOS) — The three walks here are read on `demo/lily_walls`, so they cannot be read again now: `demo/lily_walls` records nothing while it is pinned, so a zero there is not a fix. See `work/sect/the-recording-scalar-has-no-ssi-lane.md` ("What the pin hides from the k-lint rows").
- 2026-12-27 (CIW) — A fourth walk is now nine in ten of the sweep's flags: `geom_brep::LinePatchRead::Winding` (`crates/geom-brep/src/curve_face/line_patch.rs`), 344,755 of 385,434 over the three ε. The counts by decision are in `k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs`.

## The read of the walks (CIW, 2026-12-27)

**CIW takes this row**; no one holds INSTR. The way out taken is the
third, the kernel's record. It needs no change to k-lint's rules.

A sweep on a scratch branch (run 52098371843) marked every step that
settled nothing as `not_shown`. "Before" is the nightly's sweep of
2026-12-27, on an older main, so the two compare closely, not exactly.

| ε | flags before | flags after |
|---|--:|--:|
| 1e-6 | 99,499 | 1,422 |
| 1e-9 | 117,898 | about 7,300 (from the split; the log's line was cut) |
| 1.37e-12 | 168,037 | 13,335 |

| walk | before, three ε | stopping answers, still flagged | what settles, and what a wrong answer costs |
|---|--:|--:|---|
| `LinePatchRead::Winding` | 344,755 | 13,639 | a whole hull on one side of the parity ray; a wrong side is a wrong parity |
| `SplineFaceRead::PastTheBand` | 23,075 | 5,129 | a hull past the band; a wrong one drops a piece |
| `EndRunRead::Run` | 10,848 | 0 | only a run within the band; its margin is an upper bound, so a large one says halve |
| `CarrierRead::PieceClearBy` | 2,684 | 889 | a piece clear of the carrier, which is dropped |
| `CarrierRead::Piece` | 1,522 | 0 | only a piece short enough to stop at |

This row's three have no count: `demo/lily_walls` records nothing while it
is pinned. From the code, `FootClear` settles on "clear", which drops the
piece; `FootPiece` settles only on "short enough"; and
`SplineRegionRead::Carrier` settles on a cell clear of the carrier or a
foot on it. Any other reading halves again and costs only work. Each of
the three moves only if a fixture other than the lily exercises it.

**What is built.** A step that settles nothing leaves its samples as
`not_shown` (`k_stats::search_step`), and a walk that ends in a refusal
puts the judged reading back (`Wanting::rests`), so a real refusal in the
band is still flagged. No answer, refusal, order or count of steps
changes. k-lint tallies what was set aside, by decision.

**What is left.** This row's own three walks are as they were: no scene in
the sweep records them while `demo/lily_walls` is pinned. Each takes the
same door once a scene other than the lily's exercises it, or the pin goes.

**What stays.** The stopping answers are decisions at small margins, and
rules 2 and 3 go on judging them.

---
id: main-red-five-revalue-rows-and-a-lifted-stop-on-12-26
kind: issue
title: main red (slow set): five more readings of revalue_corpus are off their pins, and the dual corpus' pinned stop on loft_prism passes
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-28
pr: 11976
---

Seven slow rows of `editor-core::all` fail on main `77675aecf54` (2026-12-26) at the default ε. PR 11731's branch fails the same seven,
and each message is the same there byte for byte. Which merge moved each was not looked for.

| row | what it reads |
|---|---|
| `revalue_corpus::revalue_boss_union` | compares under the apart move, pinned under the in-step move (`:809`) |
| `revalue_corpus::revalue_boss_union_apart_to_its_parting` | counts [6028, 3864, 4968, 0], pinned [2480, 3926, 3014, 3915] (`:961`) |
| `revalue_corpus::revalue_plate_param_apart_to_its_parting` | counts [3898, 6970, 2338, 2286], pinned [3898, 7298, 2610, 2477] (`:961`) |
| `revalue_corpus::revalue_heat_sink_fins` | `SolidPointRead::Read` leaves 0 steps unread, pinned 21 (`:719`) |
| `revalue_corpus::revalue_cut_cylinder` | F54 leaves 72 steps opaque, pinned 308; F94 leaves 18, pinned 0; `SideAtInfinityRead::Side` leaves none, pinned 10 unread and 46 opaque (`:719`) |
| `revalue_corpus::revalue_loft_prism` | pinned to stop on the move it compares under; it stops on six `CensusRead::EdgesParallel` decisions that the two builds answer with different signs (`:1211`, `:847`) |
| `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` | pinned to stop at `loft_prism`'s census, and passes (`:239`): the pin is to come off |

In the six of `revalue_corpus` nothing is laundered, by the counts that each prints.

- `revalue_cut_cylinder` and `revalue_boss_union_apart_to_its_parting` have moved since
  `main-red-two-revalue-rows-count-other-steps-since-10657s-pins`, which holds their readings of 2026-12-25.
- The last row's stop is `work/scalar/main-red-dual-corpus-loft-prism-census-disagrees-f64-interval.md`'s.

## Read again with PR 11208 (2026-12-27, its head `7b73a9d4a04`, hosted run 52051587872)

Two edges that share a run, or a line, are now asked as one question, so some counts move and one stop is gone:

- `revalue_boss_union_apart_to_its_parting`: [5602, 3624, 5634, 0];
- `revalue_plate_param_apart_to_its_parting`: [3710, 6606, 2702, 2643];
- `revalue_loft_prism` no longer stops at `CensusRead::EdgesParallel`: it is "pinned to stop" and passes, as
  `at_rest_census_verdicts_match_f64_at_interval` does. Both pins are to come off.

## Read again on main `c63d6fa8b1f` (2026-12-27, a local box, the default ε)

- `revalue_boss_union_apart_to_its_parting`: [5598, 3624, 5634, 0];
- `revalue_plate_param_apart_to_its_parting`: [3710, 6606, 2702, 2640];
- `revalue_boss_union`, `revalue_heat_sink_fins` and `revalue_cut_cylinder` as in the table.

## Closed 2026-12-28 (GREEN, lane C, PR 11976)

Each row read on main `070f3ba4009` at 1e-9, 1e-6 and 1.37e-12, and each move
bisected over main's first-parent merges:

- **`at_rest_census_verdicts_match_f64_at_interval`**: `loft_prism`'s pin comes
  off. Its census agrees at `Interval` since SHELL PR 10798 (`45ca89f55de`; its
  first parent `3b6f038bceb` stops as pinned), which reads a spline's speed and
  bend over the stretch in hand, at every ε.
- **`revalue_loft_prism`** passes at 1e-9 and 1e-6 since BOXFINISH PR 11208. At
  the least ε it launders `geom_brep::ContactRead::RowSpan`, red at PR 11208's
  own merge: pinned there, on BOXFINISH's
  `work/leafrecord/loft-prisms-revalue-row-launders-a-row-span-at-the-least-eps.md` (P1).
- **`revalue_heat_sink_fins`**: the 21 steps that BOXFINISH PR 11155 named
  `ShellWitnessRead::Side` are read since BYPIECE PR 11074 (`91c4bf7844f`; the
  merge before it, `c241f034810`, leaves them unread), which hands each point
  question one solid's faces. Fewer steps unread, so re-blessed: the row owes
  F73's 19 alone, at every ε.
- **`revalue_boss_union`** (under `Apart` since ATTEMPTS PR 10503),
  **`revalue_boss_union_apart_to_its_parting`** (no parting since then),
  **`revalue_plate_param_apart_to_its_parting`** (moved first at ATTEMPTS PR
  10504) and **`revalue_cut_cylinder`** (SECT PR 10902 and later): pinned red at
  main's reading at every ε, on ATTEMPTS's
  `work/attempts/four-revalue-rows-are-pinned-red-at-mains-reading.md` (P2), which
  holds each one's readings and why none is moved before its steps are compared.

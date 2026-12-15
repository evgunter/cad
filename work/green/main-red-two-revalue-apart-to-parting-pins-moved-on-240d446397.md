---
id: main-red-two-revalue-apart-to-parting-pins-moved-on-240d446397
kind: issue
title: Main red: two revalue_corpus apart-to-parting pins moved on 240d446397 (boss_union by 12, plate_param by 16)
status: open
opened: 2026-12-14
priority: P1
cost: E
---


Two slow-set rows of `crates/editor-core/tests/revalue_corpus.rs` fail
on main at 240d446397. The assertion is at `revalue_corpus.rs:521`:
"(decisions in step before the parting, checks paired) are not the
pinned ones, which hold at every ε row". Both counts sit above their
pins by the same amount, so something on main added decisions to each
document's step before its parting.

| Row | found | pinned | parted at |
|---|---|---|---|
| `revalue_corpus::revalue_boss_union_apart_to_its_parting` | (2569, 4042) | (2557, 4030) | (2569, 7462, `pcurve_cylinder_chart_incident`) |
| `revalue_corpus::revalue_plate_param_apart_to_its_parting` | (3267, 7464) | (3251, 7448) | (3267, 8055, `point_in_loop_arm`) |

Evidence: hosted `probe.yml` run 49203635278 on main (240d446397),
`-p editor-core`, slow set, default eps. Both rows are red with the
values above. Run 49203632774 on `ux/draw-on-datum` (e6e8aa64af) shows
the same values, as did a review of PR 9164 at 861b68a4b5 in debug.
Both rows are in `.config/nextest.toml`'s `ci` slow filter, so no
per-PR gate draws them unless a diff edits `revalue_corpus.rs`.

No open row held them when this one was filed. Rows naming them are
closed or about other moves:
- `green/main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`
  is closed. It re-pinned boss_union's parting last time.
- The open `inlane/under-the-guided-lift-*` rows concern the guided
  lift's apart move, not these counts.

The question for the lane that takes this: which merge moved the
counts? The moved count is decisions, not flips (`flips: []`,
`drifted: 0`). If the move is a correct new decision in the step,
re-pin and say what moved. If it is not, fix the code that added it.

Filed by the UX orchestrator.

**2026-12-14, seen by a reviewer of PR 9310 (relayed by the SPLICE orchestrator):** the recorded count is stale. `revalue_boss_union_apart_to_its_parting` now reads (2575, 4042), against the (2569, 4042) recorded above.

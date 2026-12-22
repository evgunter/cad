---
id: main-red-two-revalue-apart-to-parting-pins-moved-on-240d446397
kind: issue
title: Main red: two revalue_corpus apart-to-parting pins moved on 240d446397 (boss_union by 12, plate_param by 16)
status: closed
opened: 2026-12-14
priority: P1
cost: E
closed: 2026-12-14
branch: pickup/revalue-parting-pins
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

## Closed (2026-12-14, PR 9309)

**Bisect.** Run on hosted `probe.yml` over the 417 first-parent merges from 523b55a7b, the merge that set the pins, to 240d44639. The cause is merge 368 (`72f181a12`), PR 9136 (`scalar/iso-reading-class-zero`); merge 367 is green.

**What moved.** Diffing the `seen` maps shows one predicate moved: `pcurve_cylinder_chart_axial` went 0 → 12 decisions in `boss_union` and 0 → 16 in `plate_param`. Each new decision is compared in step and pairs one check. There are no flips and no drift.

**Why it is right.** PR 9136 deliberately routes the cylinder's cross-section reading through its axial `class_gate`, so an exact rim now decides there instead of skipping the decision. That PR re-baselined sweep's washer counts for the same reason, but stopped its slow set before reaching these rows.

**A second move.** Since 240d44639, `boss_union` moved again, at every ε: 6 `curve_face_stored_frame_reach` decisions, pairing no check. They come from PR 9167's `within_reach`, CONIC's stand-in reach door, tracked as `work/conic/the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down.md`.

**Re-pinned.** `plate_param` (3267, 7464) and `boss_union` (2575, 4042), with doc comments naming both moves. Hosted probes are green at default ε, 1e-6, 1e-9 and 1e-12, and every floor clears.

**A third red in the file.** The PR's slow set runs every row of `revalue_corpus.rs`, and `revalue_cut_cylinder` is also red on main: "compared under another move than its pin". Its apart move now parts the builds. A separate bisect names merge 539, PR 9159 (`conic/anchor`); merge 538 is green. A probe there shows decision 971, `period_near_mark`, reading exactly 0.0 at p0 and 4.4e-16 at p1, so the anchor puts a period mark exactly on the parameter. It is filed on CONIC as `cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159` (P1). At 1e-6 and 1e-12 the moved margin rounds back to zero and the row holds `Apart` with its floor, so the parting is ε-dependent. The row stays `Apart` and is pinned red at the default ε alone (`test_utils::pinned_red::row`), on its fallback to the in-step move at 2537 decisions.

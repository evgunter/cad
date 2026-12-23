# SPARE log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/spare/plan.md`.

## Opened (2026-12-17)

Opened on Ev's direction, in chat: Fable's weekly usage is spent and
Opus's is low, so rather than start an orchestrator on a full program,
this sitting takes single rows from other programs and runs each to
merge before taking the next.
- 2026-12-17 — **Claimed `double-double-arithmetic-is-spelled-in-five-places`** from COMB (no orchestrator), branch `spare/double-double`. Raised to P1 by Ev on PR 9001 the day before, so its premise is current. Tier: single review, FULL, on Opus 5.5 (Fable's usage is exhausted; the change is a consolidation that can be read and believed, but each copy's algorithm has to be checked against the shared one, so it carries correctness claims as well as style).
- 2026-12-19 — **Closed `double-double-arithmetic-is-spelled-in-five-places`, PR 9494.** One FULL review on Opus 5.5: every correctness claim held; the style findings were taken in one fix pass (notably `Dd::square`, minted only to pass `interval-square-allowlist.sh`, dropped for the gate's own allowlist, per DESIGN [simple.checks]). Main moved under the PR for two days and the conflicts in `conic_oracle/exact.rs` were resolved by the implementer, routing main's new `Truth::step_fourth` oracle onto `Dd`; merged on orchestrator's read over that resolution. `gate ok` red only on two slow-set rows open on main (`work/shell/a-cap-moved-off-a-frustum-wedge-apex-escalates-at-the-moved-edges-region-read.md`, `work/green/main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support.md`), each reproduced with the same payload. Filed follow-ups re-homed: the `Dd`-ended interval to SCALAR, the sin/cos and dot copies to COMB.
- 2026-12-19 — Class note: `geom_core::running::Rounded::square` (used in `geom-core/src/implicit.rs`) may, like the dropped `Dd::square`, exist only to keep `interval-square-allowlist.sh` quiet (the PR 9494 reviewer, unsure). Not checked; its owner's call.
- 2026-12-19 — **Sitting paused on Ev's word** (usage back, finish what was in flight then stop). This program holds no live row; it stays `active` so a later sitting can take the next row. If none comes, the next sweep deletes the directory per `work/README.md` (Closing).

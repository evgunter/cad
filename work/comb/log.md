# COMB log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/comb/plan.md`.

## Opened (2026-09-11)

Opened in the tracker cut of 2026-09-11 (Ev's direction, in-chat;
`docs/WORK-TRACKS-2026-09.md` addendum 3). Thirteen rows moved in by
`git mv`, all from `work/code-quality/`, each with a `## Re-homed`
record.

This program is the cut's hardest track by class — eleven `H` of
thirteen, no `E` at all — and the least urgent by design. Giving the
*Last, deliberately* group a directory does not make it takeable; what
it changes is that the group now has an owner who can PARTITION the four
roll-ups, which is work that can start today and which nobody has been
doing because a roll-up in a holding directory has no lane.
- 2026-11-20 — (tracker sweep) **REROUTE merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 12 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From REROUTE` sections of `program.md` and `plan.md` (`docs/doc-ledger/reroute-merges-into-comb.md`). (tracker sweep)
- 2026-12-07 — (TESSLANE unit 6, PR 8613) `crates/mesh/src/walk.rs` is the crate-private `mesh::boundary` (`loop_edges`, `loop_half_edges`, `edge_key`, `sides`, `overused_identified_edge_in`, `edge_curve`); retired outright with the curved lane: `loop_polygon`, `wrap_strip`, `band_columns`, `strip_columns`, `unwrap_tie`, `pinches`, `require_a_meridian`, `require_two_columns`, `splits_a_straight_side`, `iso_side_starts`, `walk_anchor`, `closing_side`, `traversals`, `lifted_rows`, `side_of`, `singular_point_at`, `one_opening_key` and `gap_is_noise`. This program's open rows that cite `walk.rs` or `mesh::walk`: `S38`, `S43`. Not edited by unit 6.
- 2026-12-19 — (SPARE orchestrator, PR 9494) Filed `a-double-double-sin-cos-and-dot` here (P4): five private Taylor `sin_cos` over `geom_core::exact::Dd` and six `[Dd; 3]` dot helpers left after PR 9494 routed the double-double class (this program's `double-double-arithmetic-is-spelled-in-five-places`, closed by that PR) onto the shared type.
- 2026-12-26 — **Held for one short batch of easy rows** (EMBEDSMOOTH orchestrator, at Ev's word in chat): `wire-surgery-header-split-is-spelled-nine-more-times-by-line`. Each lane is on a branch `embedsmooth/quick-*`, and the program goes back to `ready` when they have landed.
- 2026-12-26 — **Handed back** (EMBEDSMOOTH orchestrator): the short batch has landed, and the program is `ready` again. Closed: `wire-surgery-header-split-is-spelled-nine-more-times-by-line`.

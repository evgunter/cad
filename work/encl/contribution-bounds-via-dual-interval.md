---
id: contribution-bounds-via-dual-interval
kind: issue
title: E5 contribution bounds from Dual<Interval> derivative enclosures (M10-4 deviation 3)
status: parked
blocked_on: [a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters]
opened: 2026-09-03
refs: [1627, 1638]
priority: P2
cost: M
---

M10's plan (deleted at that program's exit sweep and recoverable
through `docs/DOC-LEDGER.md` sweep 13) names in its M10-4 entry "`Dual<Interval>` enclosures
consumed for contribution bounds and E7 pruning only"; M10-4 shipped the
seed+box composition at `Dual<Interval>` (pinned at the door:
`m10_4_seed::seed_and_box_compose_exactly_at_dual_interval`) but no
report column consumes the tangent enclosure — `PerParam::contribution`
is the `Dual64` linearization at the nominal, and `PerParam::chamber_span`
the same product over the certified leaf's own half-width. M10-5's
entry names only E7 pruning, so the contribution-BOUND deliverable has
no home; this item is it.

What is owed: a per-entry bound `sup |∂m/∂pᵢ|` over the nominal's
certified leaf, read off a `Dual<Interval>` pass over that leaf (value
channel the leaf box, tangent channel the seed — the door M10-4 opened),
multiplied by the leaf's half-width — a bound, where today's column is
a point value. Consumed for contribution only, never for refusal (E9;
DL1 unmoved). Blocked in practice by the certification widths
(`crates/editor-core/src/stackup.rs`, module docs; M10-3's headline): a
certified leaf is ε-scale today, so the bound would be over an ε-wide
span. Dispatch with M10-5's pruning consumer, which needs the same pass.

Moved from STACK to ENCL on 2026-11-20, by `git mv`, when STACK merged into ENCL: STACK held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one ENCL carries.

## PR 7852 changes this row's premise (2026-12-06, a note from BOXFINISH)

Ev decided on `[ev]` PR 7852 that over a parameter box a value is its
expression and every read encloses it, and that no document is built
over a box at plain `Interval` (ERROR-DESIGN E1, E6, E12). This row plans a `Dual<Interval>` evaluation over a box, which forgets shared parameters as any interval over a box does (`work/boxfinish/a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters.md`).
The rows that carry the decision are on BOXFINISH
(`work/boxfinish/a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice.md`
lists them). Disposition is this program's.

Signed: (BOXFINISH orchestrator)

- 2026-12-06 — `boxfinish/plain-box-lane`: `Dual<Interval>` over a box of
  width no longer builds (its build of record would be a plain-`Interval`
  evaluation over the box, which PR 7852 retired), and
  `m10_4_seed::seed_and_box_compose_exactly_at_dual_interval` is re-cut
  to a box of no width. What this row's bounds would be read at is
  `work/boxfinish/a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters.md`'s
  open design question.

## 2026-12-24, tracker clean-up

Parked. `Dual<Interval>` over a box of width no longer builds, so what this bound would be read at is the open question of the row in `blocked_on`.

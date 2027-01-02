---
id: no-interval-fixture-exercises-a-leaf-that-does-not-finish-at-its-take
kind: issue
title: No executed row exercises an Interval sweep leaf that does not finish at its taker
status: closed
opened: 2026-11-14
closed: 2027-01-02
priority: P2
cost: E
---

Found by `boxfinish/chart-ends`. Corrected in that PR's fix pass, after
the review restored half the coverage.

**Restored.** A union's `NodeErrorKind::UnfinishedLeaf { input, findings }`
naming its unfinished member at a box scalar is executed again. The row is
`crates/editor-core/tests/a_turned_discs_union_names_its_unfinished_member.rs`,
the review's port of the M3 probe's turned disc: 30° ± 1° about `y`,
united with a clear copy. It refuses with
`SurfaceDatumUndecided { Cylinder, … }` at ε default, 1e-6 and 1e-12.
Which member it names is
`work/onehome/an-unfinished-leaf-names-the-copy-that-was-not-turned.md`.

**Still missing: no executed row reaches the connectedness check's
`CheckEvidence::NotAtRest` finding** (`editor_core::checks`), nor the walk
going on past it.

- The only two rows that reached it used the `Interval` square loft
  (`eval10_section_reads_the_nominal::square_loft_doc`). Once that loft's
  rims stored their chart ends, it finishes, and
  `onehome_switch_parity_interval::a_boxed_lofts_placements_finish_at_the_walks_take`
  now pins that.
- The review ran `run_checks` on the turned-disc document, whose union
  does refuse at its take. The walk reported no `NotAtRest` finding.
  Cause not found: not measured whether the walk takes each placement's
  body the way the union does, or whether the turned copy's own leaf
  finishes alone.
- The value is still rendered from hand-built values
  (`refusal_concision_chains.rs`), which cannot see whether the walk
  reaches it.

**What a fixture needs.** A document whose placement's body is
tier-2 valid and refused by tier 3 when the connectedness walk takes it.

## Lost again with placed members (fork 288, stage 1)

The turned-disc union no longer reaches `UnfinishedLeaf`: its fold finishes each member in its own frame, where the clear copy finishes, and it refuses in the Boolean instead (`crates/editor-core/tests/a_turned_discs_union_refuses_on_the_widened_copy.rs`). No executed row now reaches a union's `UnfinishedLeaf` at a box scalar.

## PR 7852 changes this row's premise (2026-12-06, a note from BOXFINISH)

Ev decided on `[ev]` PR 7852 that over a parameter box a value is its
expression and every read encloses it, and that no document is built
over a box at plain `Interval` (ERROR-DESIGN E1, E6, E12). This row asks for a fixture at plain `Interval` over a box; such a fixture is at `Sym<Interval>` now.
The rows that carry the decision are on BOXFINISH
(`work/boxfinish/a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice.md`
lists them). Disposition is this program's.

Signed: (BOXFINISH orchestrator)

- 2026-12-06 — `boxfinish/plain-box-lane`: no document is built over a
  box of width at plain `Interval` any more (PR 7852), so an "Interval
  sweep leaf" over a box is a `Sym<Interval>` leaf; the two fixtures
  this row cites (`onehome_switch_parity_interval`'s boxed-loft rows)
  run at `Sym<Interval>` there and pass. What the row asks is now a
  question about the pair's sweep leaf.

## Closed (2027-01-02): there is no taker that finishes

The switch is deleted (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`), and
`NodeErrorKind::UnfinishedLeaf` and `CheckEvidence::NotAtRest` with it. A body too wide to finish refuses at the node
that builds it, and the checks refuse the run there:
`a_sweeps_finish_is_logged_alike_by_a_drives_two_lanes_interval::a_body_too_wide_to_finish_refuses_at_its_door`.

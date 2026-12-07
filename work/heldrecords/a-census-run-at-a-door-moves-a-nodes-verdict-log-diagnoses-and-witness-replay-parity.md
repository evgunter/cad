---
id: a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity
kind: issue
title: A census run at a door enters a node's verdict log, where its predicates have no recourse words and the witness's and the replay's vectors part
status: open
opened: 2026-12-07
priority: P1
cost: M
refs: [the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build, the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime]
---

Filed by `heldrecords/split-3prime-gate` (2026-12-07). It is the
verdict-log class that the gate row's 2026-11-18 measurement names, given
a row of its own so that the flip can wait on it.

## What

When a door's finish runs the census search, the census's decisions
land in the node's verdict log. Two things move as a result.

- **Diagnoses.** The editor reads a census predicate as the node's
  diagnosis, and the recourse table has no words for it. Measured by
  `embed/records` (the gate row, 2026-11-18): six editor-core rows
  diagnose `PredicateFlip pm_census_ef_residual` where before they read
  `GroupResized` or `Upstream`. Those rows are `resolve_piece_ladder` ×2,
  `resolve_upstream_scope` ×2, `edit_ruled_carve` and
  `edit_refusal_recourse`.
- **Witness–replay parity.** Measured on `heldrecords/split-3prime-gate-measure`,
  where the split's finish runs `census::census_and_certify` (scratch
  21401b2af). At default ε, 1e-6 and 1e-12,
  `crates/editor-core/tests/witness_premises_rows.rs`
  `a_point_replay_states_the_witnesss_vector_on_curved_documents`
  stops on `vectors part on ["cut_cylinder", "cup"]`, where it is
  pinned to stop on `["cup"]`. So on `cut_cylinder` the `f64` witness's
  verdict vector and the `Interval` replay's part. Which census
  decisions part them was not traced.

## Owed

Words for the census's predicates where a verdict log reads them, and
the census's decisions logged alike at the witness and the replay (or
held off the log as the leaf's finish is). Both are needed before any
door's finish runs the census search.

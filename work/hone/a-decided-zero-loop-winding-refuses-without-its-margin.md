---
id: a-decided-zero-loop-winding-refuses-without-its-margin
kind: issue
title: loop_holds_outer refuses a decided zero winding as an invariant with no margin, and two spellings of the winding's pass set
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 8874 (`section-sense-drops-a-zero-windings-margin`),
the sibling class of that row's fix.

## What

- `chord_join::loop_holds_outer` (`crates/topo/src/chord_join.rs`, the
  `LoopSide::Planar` arm's `winding` closure, ~:5442) reads
  `Body::planar_loop_winding` and sends a decided `Zero` (and a loop the
  kernel does not wind) to `JoinError::SectionInvariant`, "does not wind
  definitely on its plane". A decided zero is band-decided, not a kernel
  invariant, and the refusal carries no margin. The shape of the fix is
  PR 8874's `loop_sense`: read `planar_loop_winding_decided` and refuse
  a zero as `k_stats::gate_rejection(WINDING_PREDICATE, decided, band,
  SizedPass::NonZero)`, keeping the invariant for the unwound loop.
- `validate.rs` tier 3 check 6, planar arm (~:8762), reads the same
  winding and flags only `Ok(wrong)`: a decided `Zero` passes silently.
  Check whether a zero-winding loop should be a finding there, or say
  in place why it is not.
- Two spellings of one pass set: `section_loops::loop_sense` names
  `geom_core::SizedPass::NonZero` at its gate rejection, and
  `merge_faces`'s `LOOP_WINDING.passes` (`SizedDecision`) names the same
  set. One constant beside `WINDING_PREDICATE` in `crate::loop_winding`
  would keep them from drifting.

## Closed

- `loop_holds_outer` answers a turn that is not read with the reader's own
  refusal (`JoinError::LoopTurn`), which carries its distance; the
  invariant is left for a loop with nothing to wind.
- Check 6 refuses a loop whose turn it does not read
  (`ValidationError::LoopTurnUndecided`), with the same distance. A slit is
  the at-rest gate's.
- The pass set is spelled once, in `crates/topo/src/loop_winding/turn.rs`,
  and no reader names one of its own.

---
id: maximal-faces-curved-arm-cannot-tell-a-licensed-curved-skip
kind: issue
title: The maximal-faces gate's curved arm cannot tell a declared continuation's recorded curved skip from an unlicensed cosurface adjacency
status: closed
opened: 2026-10-01
closed: 2026-12-24
priority: P2
cost: M
refs: [3657, 3613]
---

Found by the unit that built the continuation ruling
(`cosurface-disjoint-curved-walls-refuse`, PR 3613), whose brief asked
for the maximal-faces gate (`gate_maximal_faces`,
`crates/topo/src/boolean/reduce.rs`) to gain a curved arm "so an
unlicensed cosurface adjacency never ships from any op". The unit
stopped on that part and did not build it, because two ruled sentences
cannot both hold under any curved arm the gate can state today.

## The conflict, measured

- DESIGN's merge bullet: a declared continuation's curved group is the
  merge's recorded skip, "recorded and shipped", and "every boolean
  output is a legal boolean operand".
- The rounded two-plate stack (`crates/sweep/tests/reach_continuation.rs`,
  `the_stack_is_a_legal_operand`), every wall pair declared a
  continuation, unions to 14 faces with four `SkippedMerge` records:
  each corner fillet stays two faces, P's and Q's, on two surface keys
  of one carrier, adjacent across the z = 1 arc. That body unions
  again, with a clear plate and with a third stacked plate, because the
  gate's curved branch accepts every curved adjacency it does not
  find to be same-key planar.
- A curved arm built as the planar arm's twin (different surface keys,
  carrier ladder with sources, numeric coincidence ⇒ refuse) refuses
  exactly that body: the two fillet faces come from different recipe
  sources and their carriers coincide numerically. The licence that
  made the skip legal is the union's declaration, recorded on the
  outcome (`BooleanNaming::merge_skipped`), not on the body, so the
  next op's gate cannot see it.

## What the unit did instead

Booleans no longer create an unlicensed cosurface adjacency: an
undeclared continuation refuses at the reduction on every carrier kind
(`refuse_undeclared_continuations`). What the curved arm would add is
protection against an operand built by some OTHER op (a sweep, an
import, a hand-built body) carrying two coincident curved faces on
different keys.

## Options (not weighed)

1. The union re-keys a declared continuation's skipped curved pair onto
   one surface (and source), so the shipped form is the same-key curved
   adjacency the gate already calls canonical, and a curved arm can
   refuse every different-key coincident adjacency.
2. The body carries the licence (a recorded continuation the gate
   reads), so the arm refuses only unlicensed adjacencies.
3. The merge gains its curved rung, so no curved continuation ships
   unmerged and the arm has nothing licensed to tolerate.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the licence is the union's declared continuation (merge_skipped); under stage 4 cosurface legitimacy is structural (canonical forms). (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E builds option 3's premise only in part. The merge now reads curved pairs by their margins, declared or not (`crates/topo/src/merge_faces.rs:2255`, `faces_continue`, through `carriers_continue` at `:2344`), and `DeclaredCarrierUnsupported` is deleted. The rounded stack's union still ships its four fillet pairs as recorded skips (`crates/sweep/tests/reach_continuation.rs:291`, four `merge_skipped`; the skip reason is now the curved run's own, `PeriodClosure` in `curved_mergedoor.rs`). The gate's curved arm (`crates/topo/src/boolean/reduce.rs:582`) still accepts every different-key curved adjacency. A twin of the planar arm would still refuse that body, so the conflict stands. The licence is no longer a declaration, so options 1 and 3 (re-key, or merge the curved run) are the live ones.

## The rounded stack no longer ships a skip (tracker sweep, 2026-10-26)

On main at `bb25fa4f`, the conflict's witness is gone. The rounded two-plate stack unions to 10 faces, with four merged fillets and `merge_skipped` empty (`crates/sweep/tests/reach_continuation.rs:158`–`:190`, `a_continuation_merges_planar_and_curved_walls`). So option 3's premise, that the merge glues the curved run, now holds on this body. `the_stack_is_a_legal_operand` (`:587`) has no skip left to tolerate. The gate still has no curved arm (`crates/topo/src/boolean/reduce.rs:791`, `gate_maximal_faces`: same-key curved adjacencies pass, different-key ones reach only the planar ladder). Before building the arm, measure whether any producer still ships a different-key curved skip (`MergeSkip`'s `PeriodClosure` run, for one). If none does, the design question may be moot.

## Closed (2026-12-24, tracker clean-up): fixed

`gate_maximal_faces` (`crates/topo/src/boolean/reduce.rs`) reads `merge_faces::unmerged_pairs`, the merge's own test over every adjacent pair, planar or curved. A curved pair stands only where the merge itself records its run as skipped, and a pair the merge would glue refuses `NonMaximalFaces`. So the gate now tells a licensed skip from a missed merge, by the "maximal faces at rest" ruling its doc cites (PR 7891).

---
id: an-edge-with-no-class-whose-turn-is-not-decided-passes-tier-3
kind: issue
title: Tier 3 says nothing of an edge that has no class where its turn is not decided either
status: open
opened: 2026-12-26
priority: P2
---


Check 4 raises nothing for an edge whose class it could not read along its
whole length (`WedgeRung::Span`; `wedge_reading`,
`crates/topo/src/validate.rs`). Such an edge is asked for each turn inside it
(`geom_brep::WedgeWalk::changes`), and a decided fold or pinch refuses
(`EdgeTurnFolds`). Where that reading is not decided, or no reader follows the
edge, nothing is said, and a body stands on it.

**What that leaves open.** A fold inside such an edge passes tier 3 where

- how the faces stand at the turn is in the band;
- the reading ran out of its bounded work before it told the turn;
- the edge is no certified row of its spline faces' charts, so nothing
  follows its crease.

**The vertex too.** A vertex between two edges of the same two faces is asked
how the faces stand there only where both edges turn a decided way beside it
(`turned_vertex_errors`). An edge with a class turns as its class says, and one
without is read beside the vertex (`geom_brep::WedgeWalk::turn_beside`). Where
that decides nothing, the vertex is passed over without a word, and a fold that
was cut there passes with it.

**Three poses that pass so**, at ε 1e-9. Two walls folded over each other
round the unit circle, `two_leaned(false, leans, off)` in
`crates/sweep/tests/a_fold_that_is_cut_is_refused_at_rest.rs`, whose edges
have no class by `WedgeRung::Span`. In each, one or two of the three edges read
their turns undecided at `WedgeRung::Span`, and tier 3 has no finding of a turn:

- `leans` `[0.4, 0.0]`, cut 3 ε short of the fold (`off` −3e-9);
- `leans` `[0.0, -0.4]`, cut there too;
- `leans` `[1e-5, 0.0]`, cut a milliradian past the fold (`off` 1e-3).

Refusing the undecided answer would refuse sound bodies, whose edges have no
class for want of work and not of shape.

**Who could close it.** The first is C7's: what an edge within the band of
folding is (EMBEDSMOOTH). The second is
`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`. The third
needs a certified image for every edge of a spline face, or a reader that does
without. The census and the self-intersection certificate see a fold of any
real size whatever tier 3 says, but a finished body is gated at tier 3 alone
(`work/restfront/a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes.md`).

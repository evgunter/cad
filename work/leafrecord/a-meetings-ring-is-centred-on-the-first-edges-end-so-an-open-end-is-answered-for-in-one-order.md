---
id: a-meetings-ring-is-centred-on-the-first-edges-end-so-an-open-end-is-answered-for-in-one-order
kind: issue
title: A meeting of two ends stands at the first edge's, and its ring is measured from there, so an end left open is answered for in one order and refuses in the other
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [a-pair-of-lines-that-one-line-answers-is-refused-where-the-other-comes-first]
---

A meeting where an end of the one edge meets an end of the other has one point,
the first edge's end (`Meeting::point`, `Pair::on_a`,
`crates/geom-brep/src/curve_pair.rs`). A candidate left undecided is answered for
where it lies in that point's ring, short of the escalation (`ring`,
`first_unanswered`). The two ends can stand up to the zero apart, so a candidate
about the escalation from them is in the ring of the one and past the other's.

**Two pairs, traced** at `f64`, ε 1e-9 (K = 10), each edge from its start to its
stop. In the order given each is refused. In the other order it is one meeting,
at the ends.

| | first edge | second edge |
|---|---|---|
| 1 | `(0.9545701156050594, 0.205121967212206, -0.5637388201272067)` to `(0.9546890333743665, 0.20593782113342388, -0.5621692697148395)` | `(0.9546890330240687, 0.20593782175378125, -0.5621692702484821)` to `(0.9546890331623143, 0.20593781558962204, -0.562169278044453)` |
| 2 | `(-0.9040848237181691, 0.09724352650398127, 0.9134877813490252)` to `(-0.9046068983694996, 0.10301049433707755, 0.9108757677571198)` | `(-0.9046068989774011, 0.10301049433477488, 0.9108757678741898)` to `(-0.9046068980838674, 0.10301048525785914, 0.9108757719716649)` |

In the first, the second edge's stop is left open by its distance from the
first's line, 1.17 ε. It stands 10.008 ε from the first's end and 9.96 ε from
the second's start.

**How far it reaches.** The centre is `Found`'s, so arcs, splines and walks share
it. The window is about the zero wide, at the escalation from a meeting of two
ends. It refuses where the other order answers, and no wrong answer is known. In
a draw of 100,000 pairs of lines about the band's edge it parts 34.

**To do.** A centre that both orders share, and the ring asked of it. A row in
both orders with the two pairs, for lines and for a pair of arcs.

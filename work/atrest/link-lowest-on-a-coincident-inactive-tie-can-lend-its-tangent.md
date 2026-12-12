---
id: link-lowest-on-a-coincident-inactive-tie-can-lend-its-tangent
kind: issue
title: Link::lowest_on: a tie between two pieces that are not nearest, coinciding with the least, can lend the least its tangent
status: closed
opened: 2026-12-09
priority: P2
cost: M
closed: 2026-12-09
---


Found by the ATREST lane on `atrest/link-lowest-on-tie-tangent` (the
fix for `link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term`).
Reproduced by the R1 review of PR 8797: it takes one coincidence, not two.

## What

In `topo::Link::lowest_on` (`crates/topo/src/link.rs`, the candidate
loop after `tie_points`), every tie candidate keeps its root's tangent,
and a stationary candidate takes the tangent of the first tie it is
joined with. A tie is the locus where two pieces stand equally far
apart, but the tie candidate does not know whether those two pieces are
the nearest ones at that point. Suppose a tie between two farther
pieces lands on the same point as the least, which is itself the
active pair's tie or a smooth stationary point. Its value is the same,
because the reading takes the nearest piece there. Its tangent,
though, is the wrong locus's. `Dual::min` keeps `self` on equal
values, and the graft takes the first joined tie, so in that case the
order of the candidates decides the derivative.

It takes one coincidence: an inactive pair's tie on the least.

## What closing it takes

A row with such a coincidence: for example, a block's corner with a
segment whose least is the `x = z` tie at a point where a farther pair
also ties. Then either a tie that checks its pair is the nearest
there, through the band's door, or the tangent forfeited where two
joined ties disagree (ERROR-DESIGN E9).

## Closed

Closed in PR 8797. `Link::lowest_on` no longer takes a tangent from the
tie that produced a candidate. At a point scalar, the least's own
candidate (the first whose value is the least's) reads which pieces are
nearest it: each carrier's foot on the sphere of the read distance, on
the piece. A ray in a nearest plane counts as that plane, and an edge's
two rays as one line. The tangent comes from those pieces' own
derivatives:
- one piece, or two at a double root: the reading's own;
- two whose runs along the segment are decidedly opposite: their tie's
  motion, `λ·b_i + (1 − λ)·b_j` with `λ = a_j / (a_j − a_i)`;
- a piece whose run the band does not sign, or at an end one running
  into the segment: that piece alone;
- among several, their `max`.

An inactive pair's tie is not among the nearest pieces, so it lends
nothing. The witness is
`link::cone_oracle::an_inactive_tie_on_the_least_lends_it_nothing`
(`crates/topo/src/link/cone_oracle.rs`).

---
id: two-readings-of-whether-a-corner-holds-a-side-answer-apart
kind: issue
title: Two readings of whether a face's corner holds a side answer apart at a slit's end, beside a coincidence and in band
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What there is.** `TieReads` (`crates/topo/src/validate.rs`) answers twice
whether a face's corner holds a side strictly inside it. Both end in
`wedge_holds_tied`, and both take a tie's order from what tier 3 kept.

- `sector_holds` (`:11724`) is check 9's: a face's boundary crossing
  itself, at a corner or at a point inside an edge.
- `corner_holds_side` (`:11581`) is the edge along a face's
  (`crates/topo/src/edge_in_corner.rs`).

**Where they answer apart**, read off the code and not measured on a body:

| The corner | `sector_holds` | `corner_holds_side` |
|---|---|---|
| its two bounds lie on one carrier, a slit's end | the bounds' turn is read at first order, and two that leave along one ray hold nothing | `Inside`: the face is all round it |
| the side lies on a bound's carrier, or in band of a straight bound | read at first order: not inside, or an escalation in band | `Settled`, whatever the other bound reads |
| the side is tied to a bound, and tier 3 refused the tie | `RefusedTie`, which check 9 passes over | `Settled` |
| a sign the answer needs is in band | the escalation, with its margin | `Undecided`, which its caller reads as inside |

The last is a difference of what each reader does with no answer. The first
is a difference of answer for one corner.

**Under the two are three readers of a pair of sides**: `sides_pair` (the
edge along a face's, at one vertex), `ray_pair` (check 9's, at one vertex,
at two on one point key, and at two places) and `kept_pair`, which both end
in at one vertex. `sides_pair` and `ray_pair` each ask `tied_vertex::tied`
first and each say what a pair that no tie orders is. One reading of the
corner would leave one of the pair.

**What is owed.** One reading that says which of these it met, with each
caller deciding what that means to it, and a row at a slit's end that asks
both.

Found while merging main into the gate, where main's `sector_holds` and the
gate's `corner_holds_side` met.

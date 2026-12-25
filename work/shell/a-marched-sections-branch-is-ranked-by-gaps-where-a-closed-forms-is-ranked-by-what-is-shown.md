---
id: a-marched-sections-branch-is-ranked-by-gaps-where-a-closed-forms-is-ranked-by-what-is-shown
kind: issue
title: A marched section's branch is picked by comparing gaps at feet, where a closed form's is ranked by what is shown
status: open
opened: 2026-12-24
priority: P1
cost: M
---

The offset door picks which loop of a section a moved edge follows, and
asks it in two ways (`crates/topo/src/offset_derive.rs`):

- **a closed form** (`nearer`): one branch wins only when the other is
  *shown* to stay past the distance at which the winner was seen. A foot
  that stopped at the wrong place decides nothing. Its comment gives the
  reason: a search begun on an oval's axis of symmetry can stop at the
  oval's farthest point.
- **a marched section** (`continuing_at`): each component's gap is its
  distance at the foot that the search found, and the smaller gap wins.
  A foot that stopped too far makes the right loop's gap too large, and
  the other loop can win.

Two things keep the second from a known wrong answer: a component must
turn about the two surfaces as the old edge does, and three points of the
edge must name the same component (`BranchesPart` otherwise). No pose
among the 970 of PR 10381's two reviews picks the wrong loop. Neither is
a proof, and it is one question with two readings.

What would close it: the marched pick ranks by the reading that `nearer`
makes, over the component's own run, and the two share it. A row begins
the search on a loop's axis of symmetry.

## Done

Both picks go through `shown_nearest` (`crates/topo/src/offset_derive.rs`), which
ranks two branches by `nearer` over each one's own run. The row is
`offset_derive::branches::a_component_whose_foot_is_not_found_is_ranked_by_what_is_shown`.

What still rests on a foot: whether a component is a candidate at all. Its turn
about the surfaces, and whether it runs with the edge, are read at the least of
its knot spans' feet (`passes_nearest`), which is not shown to be its nearest
point. A foot at a wrong place could drop the right loop there. The three points
have to agree, as before.

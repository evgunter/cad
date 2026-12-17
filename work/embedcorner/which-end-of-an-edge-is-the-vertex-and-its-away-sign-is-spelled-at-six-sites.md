---
id: which-end-of-an-edge-is-the-vertex-and-its-away-sign-is-spelled-at-six-sites
kind: issue
title: Which end of an edge is a corner's vertex, and the sign of its parameter away from it, is spelled at six sites of injective.rs
status: closed
opened: 2026-12-02
priority: P1
cost: E
refs: [a-corner-of-two-curves-is-read-as-no-run]
closed: 2026-12-03
branch: embedcorner/which-end
pr: 8056
---

## Finding

From review A of PR 8028 (`embedcorner/curve-corner`, its style note
S2), filed by that lane at the orchestrator's ruling.

`crates/topo/src/injective.rs` decides, for an edge at a corner, which
of its ends is the vertex and which way its parameter runs away from
it, by keying on `ends[0] == v`, at six sites, each spelling the same
logic its own way:

- `curve_onward` (`from_start`, `tv`, `wanted`, the run's order);
- `away_product` (the tangent away from `v`, negated at the end);
- `graph_run` (`away`, `±1.0`, `None` where `v` is neither end);
- `straight` (`from_start`, the direction and ends swapped);
- `present_vertex_corner` (`from_start`, `t_v`, `away`);
- `leaves_line` (`t_v`, `away`, the pieces' order and the vertex's
  piece).

Nearby, `through_of`'s `start`, `present_curved`'s run `start` and
`present_line_corner`'s `vm` read the same fact.

## What is needed

One home for "the end of an edge at a vertex": which end, its
parameter, and the sign of the parameter away from it, `None` where
the vertex is neither end; each site reads it. No behaviour changes.


## Closed

Built by PR 8056 (`embedcorner/which-end`). `End` beside `Rim`
(`End::of`, `End::pick`, `End::away`) is the one home; the six sites,
the three nearby readers, `convex`'s `away` and the two line corners'
`leaves_line` argument read it, and `Through`, `RunOn` and `RunEnd`
carry the `End` in place of a start flag. No reading moved: the
`injective::` rows at both ε, the embedding suite, and the tour walk
byte for byte, before and after.

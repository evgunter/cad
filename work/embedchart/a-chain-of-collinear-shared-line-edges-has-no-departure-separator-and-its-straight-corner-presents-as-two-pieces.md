---
id: a-chain-of-collinear-shared-line-edges-has-no-departure-separator-and-its-straight-corner-presents-as-two-pieces
kind: issue
title: A chain of collinear shared line edges (a 180° cut, flush prisms across EMBEDGATE's span ties) gets no departure separator: planes_through's d×e vanishes and three pieces match no arm, and present_plane presents the straight corner as two pieces
status: closed
branch: embedchart/collinear-chain
pr: 9317
opened: 2026-12-14
closed: 2026-12-15
priority: P1
cost: M
---


## Finding

Filed at EMBEDGATE's request (2026-12-14). The diagnosis is EMBEDGATE's: `work/embedgate/the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line.md` on `embedgate/gate`, merged there by PR 9291, with file:line throughout. The line numbers below are from that branch. These refusals block the gate landing. They fail closed; the bodies are valid prisms, flush or touching along one line.

1. **`planes_through`** (`crates/topo/src/injective.rs` ~16192–16198).
   - With two shared line pieces it builds `n = d × e`. The pieces are collinear at a 180° cut, so `n = 0` and ψ ≡ 0 parts nothing.
   - Three collinear shared pieces fall to `_ => None`.
   - Proposed fix: a chain of collinear shared line edges is one line. Build the `about` plane through it, with `On` listing every rim of the chain and their ends.
2. **`present_plane`** (~6592, ~6910; `vertex_shared` ~6612).
   - A straight corner, two line edges meeting at a vertex on one line, is presented as two pieces. The bisector plane of part 1 then vanishes along the unshared collinear edge, which that piece's zero does not name, so `read_apart` cannot sign it strictly.
   - Proposed fix: read such a corner as one `along` side over the chain, its zero `Side` over every shared edge of the chain.

A third part, `cusp()` reading a flat pair across a tie as a wedge (~16748/16761), rests on EMBEDGATE's tie reading, and EMBEDGATE takes it. With only that part fixed, the SecondOrder refusals become Departure ones, which parts 1–2 must then certify.

Witnesses, both on `embedgate/gate` (on main without the gate they build):
- Departure: `three_prisms_flush_along_one_line_build_undeclared_in_every_member_order`, step 3, faces 3v1/15v1.
- SecondOrder, then Departure once `cusp` is fixed: `four_prisms_touching_along_one_line_build_one_body_in_every_member_order`, step 4, faces 8v1/26v3.

Census: 15 piece-key refusals, which should all build once all three parts land.

## Couplings

`present_plane` is EMBEDCORNER's presentation code. Part 2 changes how a straight corner presents, so it gets dual review and a log line for EMBEDCORNER. The fix must be measured on a branch carrying `embedgate/gate`, since main has no witness.

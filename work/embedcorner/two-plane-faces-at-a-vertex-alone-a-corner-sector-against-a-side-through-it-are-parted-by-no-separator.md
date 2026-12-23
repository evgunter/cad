---
id: two-plane-faces-at-a-vertex-alone-a-corner-sector-against-a-side-through-it-are-parted-by-no-separator
kind: issue
title: Two plane faces of one solid at a vertex they share alone, one a two-line corner's sector pair and the other a side running through the vertex, are parted by no first-order separator, so a valid union splits to the depth floor and refuses
status: closed
opened: 2026-12-15
priority: P1
cost: M
branch: embedcorner/sectors-at-a-vertex
pr: 9515
closed: 2026-12-19
---


## Finding

Found by the EMBEDGATE landing census of the at-rest gate
(2026-12-15), which traces the reds of PR 9341's closure run
(run 49464544852) that fail on the gate and pass on main. The probe was
measurement only and is not on any branch: `embedgate/gate` at
`9c2e89f274`, CI's closure config (`--profile ci`, opt-level 1), a
print at each `Uncertified { Departure }` refusal and at `first_order`'s
`Split` returns.

**Witness.** `sweep::all`
`rest_nested_strut::a_pinch_apex_meeting_one_vertex_builds_in_either_order`
(`crates/sweep/tests/rest_nested_strut.rs:106-114`). The union with the
pinch first builds on main `adb627477f`, and the test's volume check
passes there. On the gate the union refuses
`Uncertified { a: 17v3, b: 18v5, shared: Vertex(35v1), arm: Departure }`.
The faces are plane `17v3` and plane `18v5`. So a valid body is refused.

**What refuses.** The pair shares vertex `35v1` alone:
`Near { edges: [], vertices: [35v1] }`. Its departure `Split`s at every
depth until `CellBudget::Depth` (depth 69, the cells about `2e-6` in
each chart) turns the split into the refusal
(`crates/topo/src/clearance.rs:2731`). Every split on the way is
`first_order`'s last return (`crates/topo/src/injective.rs:18414`): both
faces are presented, and no separator parts them.
- `17v3` is a two-line corner's sector pair. It has two pieces, each
  `Zero::Point(XLo, YLo, 35v1)`, `corner: false`.
- `18v5` is one piece, `Zero::Through(YLo, Along { edges: [59v3], .. },
  35v1)`, `corner: true`. That is a side running through `35v1` on line
  edge `59v3`.

Each separator `first_order` tries:
- **The carrier arm** (`two && creased`, `injective.rs:18135`; no class
  is read, since no edge is shared). `sign_on` with no `On`
  (`injective.rs:17644`) answers `None` both ways: `18v5`'s carrier
  against each of `17v3`'s two pieces, and `17v3`'s against `18v5`'s
  piece.
- **`pieces_parted`**, the planes through the shared cell and the
  graph (`injective.rs:18304-18307`): no piece pair is parted.
- **The re-presentation against `{v}` alone** (`injective.rs:18368`) is
  skipped, because `near.edges` is empty. Its comment reads "the
  presentations against `v` are the pair's own, which the planes above
  have read".
- **`cusp`, `notched` and `seamed`**: none.

**Unread.** Both carriers are planes, and each is unsigned against the
other face's pieces. That suggests the two faces lie in one plane at
`35v1`: a pinch apex meeting a vertex, two sectors of one plane that
touch at a point. This census did not read it. If it holds, a plane
through `35v1` square to the common plane, between the two sectors,
separates them, and `planes_through` (`injective.rs:19674`) does not
offer it.

Neither EMBEDCHART's vertex-alone rows nor EMBED's stuck-partner row
covers this pair. In those rows a face is stuck, or both faces are read
on through the vertex; here both are presented, and only one is read
through.

## What is needed

Read whether the two faces are coplanar at `35v1`. If they are, a
separator of two coplanar sectors at a shared vertex is owed. If they
are not, the carrier arm's unsigned reads are to be traced.
`rest_nested_strut` is a gate-landing blocker: it is valid on main and
refused on the gate.

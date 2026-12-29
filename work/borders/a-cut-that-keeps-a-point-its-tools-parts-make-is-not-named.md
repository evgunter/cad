---
id: a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named
kind: issue
title: A cut whose tool's parts were put together by an Assemble refuses its names where it keeps a point at which two of the parts' rims cross
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: borders/a-point-a-tools-parts-make-is-named
closed: 2026-12-29
---

## What a user meets

A bolt stands on a plate and hangs over the plate's edge. The two are put
together as an `Assemble`, which is cut from a block that holds the point
where the bolt's bottom rim crosses the plate's top rim. The names refuse
(`SeamVertexShape::FusedToolPoint`): "... stands where parts of the
cutting tool meet. Recourse: unite the tool's parts first, and cut with the
union". That way round builds. So does a cut that does not hold the point
(`a_bolt_over_its_plates_edge_refuses_only_where_the_block_holds_the_crossing`,
`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`).

So does a bar that lies right across what is under it, wherever the block holds
an end of the crossing (`a_bar_over_its_supports_edges_is_a_piece_of_a_piece`,
same file):

| Under it | Bar | Cut from |
|---|---|---|
| ±0.3 × ±0.3 × 0..0.2 | ±0.1 × ±0.5 × 0.2..0.5 | ±0.6 × ±0.6 × 0.1..0.4 |
| ±1 × ±0.5 × 0..0.2 | ±2 × ±0.2 × 0.2..0.4 | -3..3.5 × ±0.4 × 0.1..0.3 |
| x -1.5..-1, ±0.25 and 1..1.5, each ±0.5 × 0..0.2 | ±2 × ±0.2 × 0.2..0.4 | -3..3.5 × ±0.4 × 0.1..0.3 |

P1: the design names every point where lines meet
(`crates/editor-core/src/names/README.md`, Vertices), and this one is refused.

## Why

The cut unites its tool's parts before it cuts (`crates/topo/README.md`,
`[topo.cut-material]`), and that union makes the point. Its name would be an
`EdgeCrossing` of the two rims, each with its sense against the other part.
The union reads those senses (`BooleanNaming::edge_classes` of the fold's
step), and the cut hands the step's naming out (`ToolStep::naming`,
`crates/topo/src/boolean/discard.rs`), in the step's own keys. The naming of
the cut does not read its classes. `Through::crossings` already knows which
of the tool's edges cross there, and tells it to the coincidence rows only.

`work/seal/a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face.md`
says the same of the crossing vertices of `big − cross`, from reading the
code. This row takes that point over.

In a probe of 1,130 scenes, 1,470 cuts by assembled tools refuse with this row's words,
and all of them at a vertex that the union made. Another 21 refused at an edge that the
union had joined, or at its end. They build
(`a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only`).

## Done when

The naming reads the classes that the union read at a point it made. The cut
is then named, with one set of names in every order of the parts, and the
*Not yet* in `[topo.cut-material]` comes out.
The rows that pin the refusal read `PARTS_MEET` in the test file above, and
turn over to the names.

## Read 2026-12-26 (nothing run)

Still so in the code. `Through` (`crates/topo/src/boolean/material.rs`) has no
field for a step's `edge_classes`; `crossings` holds cells alone, with no sense.
`Through::restate` only re-keys the cut's own rows, and `Through::vertex` hands a
minted point back under its material key.
The refusal `fused_tool_point` has two sites in `senses_at` (`emit_topo.rs`): a
class row whose edge reads `OperandEdge::Unread`, and a tool edge classed on one
side of the vertex only. The second is likely this row's, since each rim ends at
the point in the fused tool. A cure that carries classes must pass both
`Through::of` (several steps) and `Through::absorb` (several fused groups).

## A second shape of the point (from BYPIECE, 2026-12-26)

Taken over from BYPIECE's
`a-vertex-where-a-cuts-tool-pieces-cross-has-no-name`, closed as the same
question. `t − (x ⊔ y)`, two crossed bars cut out of a block `t` that holds
the place where their skins cross: the kernel builds one solid, 14.75, and the
names refuse `UnsupportedSeamVertex { shape: FusedToolPoint }` at f64 and at
`Interval`. There an edge of one bar pierces a **side** of the other, and no
two rims cross, so the name is not an `EdgeCrossing`. Pinned by
`a_cut_leaving_the_crossing_of_the_bars_skins_refuses_its_names`
(`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`), which turns
over with this row too. Uniting the bars with a node of their own names it.

Not run: a tool whose pieces *rest* on each other, where an outline crosses a
seat's rim.

## Closed (2026-12-29)

The point is a vertex of the tool, named as a union of the parts names it: the `Crossing`
or the `EdgeCrossing` of the tool's own lines there, whatever of the block meets it. The
kernel tells which of the united tool's vertices it made (`ToolFold::vertices`), and the
lines and their senses are read off what the united tool kept there (`ToolEdges::at_vertex`,
`crates/editor-core/src/names/tool_edges.rs`), so no class of a step's union has to be
carried through the ones after it.

Held by `a_point_that_a_cuts_tool_made_is_named_for_the_tools_lines` and the rows that were
pins here (`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`). Each checks
every vertex of the cut against the cut by the parts' union.

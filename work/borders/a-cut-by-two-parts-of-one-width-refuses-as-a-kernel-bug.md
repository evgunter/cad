---
id: a-cut-by-two-parts-of-one-width-refuses-as-a-kernel-bug
kind: issue
title: A cut by two parts, one lying right across the other's top, refuses its names as a kernel bug: a piece of a face held as several borders no recorded discard
status: dispatched
opened: 2026-12-25
priority: P0
cost: M
branch: borders/a-fused-tools-steps-are-named
---

## What a user meets

A block stands on another of the same width, flush with it on two opposite
sides and set back on the other two. The two are put together as an
`Assemble` and cut from a block that holds both. The names refuse: "name
emission found a kernel bug ... a piece of a face held as several borders no
recorded discard between them. There is no way through". Both member orders
do. The recipe is fine, and uniting the two first builds.

| Lower, x × y × z | Upper | Cut from |
|---|---|---|
| ±0.3 × ±0.3 × 0..0.2 | ±0.3 × ±0.1 × 0.2..0.5 | ±0.5 × ±0.5 × 0.1..0.4 |
| ±0.3 × ±0.3 × 0..0.2 | ±0.1 × ±0.5 × 0.2..0.5 | ±0.6 × ±0.6 × 0.1..0.4 |

The second is a beam across the lower block, longer than it, and it refuses
with the same words. So does a bar lying across a wider plate, cut from
a block that holds neither end: plate ±1 × ±0.5 × 0..0.2, bar ±2 × ±0.2 ×
0.2..0.4, block -0.9..-0.3 × ±0.4 × 0.1..0.3 (measured on that fix alone). In
each the upper part leaves the lower one's top in two pieces.

Two more, whose blocks hold the bar's whole length. Main refuses both in
every order of the parts with these words, 26 orders in all, and builds both
when the parts are united first (volumes 1.41 and 0.76):

| Supports | Bar | Cut from |
|---|---|---|
| ±1 × ±1 × -0.1..0.1 | ±2 × ±0.2 × 0.1..0.3 | -3..3.5 × ±0.5 × -0.05..0.25 |
| x -1.5..-1, ±0.25 and 1..1.5, each ±0.5 × 0..0.2 | ±2 × ±0.2 × 0.2..0.4 | -3..3.5 × ±0.4 × 0.1..0.3 |

`a_bar_over_its_supports_edges_is_a_piece_of_a_piece`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`) pins the
refusal and turns over with this row. Measured at `f64` on main's naming and on the fix of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`.

P0: a bar laid across a plate and cut out of a block is a plain verb on plain
geometry. It refuses in every order, in words that send its author to report
a bug.

## Where

`emit_topo.rs`, the pass that names the pieces of a face held as several.
The face is divided by the fusing and not by the cut, so the likely cause is
that the cut's discard rows (`BooleanNaming::discards`) hold only the cut's
own: the faces that the inner union dropped between the pieces are in its
steps' rows, which `Through::restate` (`crates/topo/src/boolean/material.rs`)
does not pass on. Read from the code, and not checked.

## Read 2026-12-26 (nothing run)

The likely cause under "Where" does not hold in the code as it stands. The
fused tool's own losses do reach the cut's rows: `lost_after`
(`crates/topo/src/boolean/material.rs`) gathers each step's discard rows,
`Through::lost_in` finds the cut's edges along them, and `Through::restate`
pushes one `DiscardRow` each, with `bordered` empty and the stretches in
`bordered_through`.

So a row is either absent or present and not met. The words come from two
places in `emit_topo.rs`: a holder that meets no wall while another has the
same `holds`, and a tie of a name in which one row is `undivided`. Two places
where a stretch can drop out: `lost_after` keeps a step's `bordered` stretch
only where the edge is in that step's `seam_edges`, and `lost_in` needs the
cut's edge to reach the recorded key by `split_parent` or `killed_lineage`.
Next step: print `Through::lost` and the pushed rows for the first scene.

Also: these faces are planes, so `Obstacles::held_walls`
(`crates/editor-core/src/names/borders.rs`) reads them by `plane_walls`. That
does not read the stretches first: a lost region borders a piece only where a
`RegionSide` of it shares a `Line` with the piece's edge and the two run beside
each other (`runs_beside`). A region in the cut's operand B gets its lines from
`of_joined`, up `rim_chords`, `carved_lineage` and `split_parent`. So a line that
does not match there is a second candidate, not told apart from the first.

---
id: a-plane-horn-at-one-tied-end-is-read-from-its-line
kind: unit
title: A plane face's horn (a line and an arc leaving a vertex along one ray) is read from its line, the arc's side taken from tier 3's tie, at one tied end as the lens is at two
status: closed
opened: 2026-12-12
closed: 2026-12-14
priority: P1
cost: M
branch: embedcorner/horn-one-end
---


## Where it comes from

This is the outcome of the line–arc junction design fork (2026-12-12; three designers, agreed in round 1; record on `analysis/design-fork/a-line-arc-junction-on-a-plane`).

DESIGN's "A side, and the order it is read at" (PR 8624) reads a corner from the edge the other bends onto, at its order of contact:
- **a straight corner:** read by the bend's sign and the dip within ε. That is EMBED's unit `a-straight-angle-corner-of-one-face-is-read-one-order-up` (`embed/corner-order-up`).
- **a horn:** a body's tangency, whose side is tier 3's kept tie.

Today the horn has an order-two reader only as a lens, tied at both ends (`lens_leaves`).

## The unit

Generalise the lens reading from "a tie at both ends" to "a tie at each end in reach", feeding `present_plane_corner` (and `present_line_corner` where it shares the decision).
- Build it in the sign-and-dip form of `embed/corner-order-up`, stacked on that branch, not on main's levers. PR 8634 deletes the levers.
- Before reading the side from `Tie::parting_dir`, check its documentation: it is "the whole parting, never a horn's part of it in its face's plane". On a plane face both edges lie in the plane.
- PR 8142's dropped plane horn reader stays dropped. This is the one corner reading, not a reader of its own.

**Witnesses:** 16 `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling` asks that `embed/corner-order-up` plus main leaves `Departure` at a shared line (`10v5/14v1`, `5v1/12v5`, `2v1/16v1`, `10v3/15v1`), and row 2's form-1 table (`a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`), re-measured.

## Closed

2026-12-14, by PR 9069 (`e2dc784775`). The horn branch of
`present_plane_corner` reads a tie at one end from its line, the arc's
side taken from tier 3's tie (`lens_leaves`), as the lens is read at
two. Main's `Sign`-typed `line_away` from PR 9110 is kept in the
fallback calls. The endpoint census is unchanged at `injective.rs`
366/142; `injective::`, `tied_vertex` and `tier3` pass 746/746 at the
default ε and at 1e-6.

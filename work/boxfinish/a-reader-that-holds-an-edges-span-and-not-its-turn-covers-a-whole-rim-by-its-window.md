---
id: a-reader-that-holds-an-edges-span-and-not-its-turn-covers-a-whole-rim-by-its-window
kind: issue
title: A reader that holds an edge's span and not its turn covers a whole rim by its window, and loses a bound over a box
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [9982]
---

Found while curing `pin_in_bore`'s bore radius (PR 9982). A closed rim
covered as the window `[t0, t0 + 2π]` loses its support's lower bound
over a box of directions, where the crest stands at the window's seam:
the reader takes the hull of the crest and the seam's end. Covered by
its whole carrier (`geom::cover::CoverSpan::Whole`) it asks nothing.

Topo's edge covers read `EdgeCurve::cover_span`. These readers are
handed a carrier and its parameters, so they cover a whole rim by its
window:

- `topo::cover::arc_cover` and its callers: `clearance`'s face boundary
  (it holds the `EdgeCurve`; its comment says that a window an ulp wider
  moves every halving), `containment::arc_distance_floor` (and
  `held_arc_floor`, through `Curve3::nearest_over`),
  `sphere_region`'s aim, `replace_face`.
- `topo::cover::piece_reach_bounds`, `minted_face_cover`;
  `wedge_reach`; `injective`'s arcs.
- `geom_brep`: `session_box::edge_in_box` (certification's ask, before
  the turn is stored), `extent`'s span covers and `extent::near_run`,
  `curve_face`'s undecided window, `curve_face::pose`,
  `curve_face::composite::walk::lever_length`, `props::curved`'s rims.
- `sweep::blend::surgery::boxed_reach`; `step_import`'s spec spans.
- The readers of an `ArcWindow` over a span that may be a whole turn:
  `geom_brep::pcurve_cache`'s `channel_span` and its spiric image's box,
  `pcurve_cache::rate`'s spiric window, and
  `geom::surfaces::along`'s `Surface::jet_along`.
- `editor_core::mate::reach`, a profile arc's cover over its swept angle.
- `Surface::cover_over`, whose two windows are `ParamWindow`s, so a
  chart rectangle that wraps is its window too.

The cover is sound either way: only a bound over a box is wider. None
is measured to leave a document undecided; most read a lever or a far
distance, where the loss is of second order or none.

**Done when** each reads the edge's `cover_span`, or says why its span
is never a whole turn.

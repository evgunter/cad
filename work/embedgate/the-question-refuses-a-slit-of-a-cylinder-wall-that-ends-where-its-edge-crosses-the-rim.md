---
id: the-question-refuses-a-slit-of-a-cylinder-wall-that-ends-where-its-edge-crosses-the-rim
kind: issue
title: The question refuses a slit of a cylinder's wall that ends where its edge crosses the wall's rim (Uncertified, Departure)
status: open
opened: 2026-12-24
---

## Finding

A line edge along a ruling of a cylinder's wall that runs on past the wall's rim is a slit of the wall up to the crossing. The tie is read (`census/ties.rs`, `cells_in`), and the question then refuses the wall against each of the edge's own faces: `Uncertified { shared: Edge(<the slit's piece>), arm: Departure }`. Pinned by `record_ties::an_edge_along_a_ruling_is_a_slit_of_the_wall` at height 0.8. Ending inside the wall, or at a vertex on its rim, the same edge reads embedded.

Read off the code, not dumped:
- **The edge's own face** runs on along the ruling past the slit's end, so its zero set against the wall's carrier runs past the shared cell, and `past_read` in `crates/topo/src/injective.rs` takes that only against a presented partner.
- **The wall** is not presented at that end. Three edges meet there, the slit and the rim's two pieces. A plane face's loops have their one visit cut in two by the slit (`the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex`), and a chart face has no such cut.

No Boolean is known to need it. The finish refuses the same body before the question does, since the sides where a line crosses a circle in a curved face are undecided.

## Next

Cut the visit on a cylinder's chart as `present_plane` does, once those sides are read.

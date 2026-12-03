---
id: a-cylinder-node-reads-no-corner-of-its-two-ellipses
kind: issue
title: Where two equal cylinders with meeting axes are tangent at a node, no reading parts their faces at the node's corners: both ellipses shared (a lens pinched to the vertex, coincident to first order), one shared, or the vertex alone
status: dispatched
opened: 2026-12-02
priority: P0
cost: H
branch: embedchart/node-corner
refs: [departure-reads-no-curved-corner-off-its-shared-edge]
---


## Finding

Cut from `departure-reads-no-curved-corner-off-its-shared-edge` by its trace, `embedchart/trace-curved-corner` (`80b1c67f5b`, `measure/embedchart-trace-curved-corner.md`, measured on EMBEDCORNER's curve-corner head `8fd9ded998`). Twelve witnesses (`bisector_nodes` ×7, `verbs_germarms2` ×2, `verbs_germarms2_interval`, `node_probe_rows` ×2) refuse at `beside_curve`'s unread corner on both cylinders, at `departure`'s both-stuck return. At the node the two cylinders are tangent and their two ellipses cross at 90° in the common tangent plane `T`. Three corner kinds, summed over refused cells: **both ellipses shared** (600 face-sides): the pair is one wedge of each cylinder between the same two arcs, a lens pinched to the vertex, coincident to first order, so no separator whose first-order part is nonzero on `T` parts them; `ψ = f₁ − f₂` (the carriers' difference, `y² − z²` for `x²+y²=1`, `x²+z²=1`), the product of the two ellipses' planes, has one strict sign on each wedge. **One shared** (436): the partner is the adjacent wedge across one arc `E₁`; `E₁`'s plane is transverse to both cylinders at the vertex and parts them at first order — read as the curve alone, continued, with the other (curved) edge decided onto its face's side (an extension of `leaving`, not of `curve_onward`, whose run puts the zero on the other ellipse). **Vertex alone** (118): opposite wedges of one cylinder; a plane through the vertex across the headings parts them. Probes on the trace branch (`TMP_PROBE_PERIODIC`, `TMP_PROBE_BOTH`) moved the refusals deeper but turned none: where both faces become runs over the same arcs they end unparted, since `graph_of` refuses two running faces. The module doc's "second order … is not built" is written for a wedge-0 edge; at a vertex it is not typed.

## Lens split off (orchestrator, 2026-12-03)

PR 8052 reads the vertex-alone and one-shared corners. The both-shared lens is a second-order question and now has its own row, `a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order`. This row closes when PR 8052 merges.

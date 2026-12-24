---
id: a-donut-and-drum-document-certifies-no-leaf-over-a-box-in-the-drum
kind: issue
title: A donut unioned with a drum certifies no box leaf: a box in the drum's radius stops at the pierce roots, and one in its height at a torus and cylinder germ section with no symbolic lane
status: open
opened: 2026-12-23
---

Found while building the torus gap's move form (2026-12-23). A small
document, a donut unioned with a drum whose axis stands parallel to its
own, builds at `f64`. A drive over a box of `±1e-9` or `±1e-6` in one of
the drum's lengths certified 0 of 64 leaves, on main `bee7a05b6`.

- **The drum's radius**: stops at `CurvedPierceEscalated`, at the pierce
  roots of an arc on a cylinder (`ArcCylinderRoots`).
- **The drum's height**: stops at `GermSectionUnbuilt` for a torus and a
  cylinder, because that section has no lane at the symbolic scalar.

Neither is the torus gap: its log over a box is the `f64` build's
(`the-torus-gap-sweep-logs-a-verdict-a-cell-so-a-box-parts-from-its-witness`).
The probe that built the document is not in the tree, and the box's own
looseness was not separated from the pierce roots' decision.

## Done when

Each of the two stops is answered or shown to be right for the box it
refuses, and a row drives such a document over a box in each length.

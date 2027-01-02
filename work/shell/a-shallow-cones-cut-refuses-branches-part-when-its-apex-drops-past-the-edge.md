---
id: a-shallow-cones-cut-refuses-branches-part-when-its-apex-drops-past-the-edge
kind: issue
title: A shallow cone cut along its axis cannot be offset inward by a wall its size allows: the old edge's points fall on both branches
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by a review of PR 12078 (2026-12-28). Run, not only read.

A cone of radius 1 and height 0.25, cut at `x = 0.1` and the part past the
cut kept, refuses the general offset door inward by 0.03 with
`SectionVerdict::BranchesPart`. The move drops the apex by 0.12, so the old
edge's three quarter points stand some beside one branch of the moved
hyperbola and some beside the other, and
`offset_derive::section_components` follows an edge only where all three
name one component.

The refusal is typed and the body is untouched. The branch is the one on the
nappe that the face stands on, which the door knows
(`offset_nappe::face_nappe`): an offset keeps a face on its nappe.

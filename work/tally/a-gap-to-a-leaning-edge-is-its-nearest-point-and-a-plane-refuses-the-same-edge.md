---
id: a-gap-to-a-leaning-edge-is-its-nearest-point-and-a-plane-refuses-the-same-edge
kind: issue
title: A gap to a leaning straight edge reads its nearest point against a face, and refuses it against a plane
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11282
priority: P2
cost: M
design: true
---

**What happens** (`crates/editor-core/src/eval/measure.rs`, read on main,
2026-12-26). `gap` between a straight edge and a plane face is the offset
of the edge's lower end, at any lean (`face_reads_edge`). Between the same
edge and a plane *pose*, `line_off_plane` first requires the edge to be
parallel to the plane, and refuses otherwise. One word has two meanings.

**Why it is a question.** [ev] PR 11282 proposes that a measure between
faces is one number true of every point, or a refusal. By that rule both
would ask for one number. But a contact found where a leaning edge
touches a face at its end has to stay sayable as `Gap = 0`, or be stated
over the vertex. Which findings need the nearest-point reading is not
known, and is the first thing to find out.

**A neighbour, not checked further:** two large faces that touch over a
small overlap, and lean by more than ε over each whole face, are found as a
contact while `gap` refuses in both orders, so no assertion says it.

## Closed

ERROR-DESIGN E3 has a form for each meaning: `offset` for every point of the
edge, and `least offset` for its closest. The build is in
`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`, and the
neighbour above is named there as not covered.

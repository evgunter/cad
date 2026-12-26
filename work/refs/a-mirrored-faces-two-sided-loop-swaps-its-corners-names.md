---
id: a-mirrored-faces-two-sided-loop-swaps-its-corners-names
kind: issue
title: Moved from a face to its mirror image, a profile holding that face's two-sided loop swaps the names of its two corners
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by FACELOOP's U2, as one of its checks. A corner swept from a face's
own loop is named by the two edges that it lies between, in the order of the
face's walk (`ProfileVertexRef::Between`; `crates/editor-core/src/names/README.md`,
N1 "a face's own loop"). A mirror reverses the walk and marks no name (N1,
*Not yet*). With three sides or more a corner's reversed pair names nothing,
so a selection of it refuses. With two, the reversed pair is the other
corner's name, and the selection moves to it in silence.

**Measured.** A half disc (a line and an arc) extruded by 1, and mirrored
(`Node::Mirror`) over its own end cap. A profile drawn on the end cap holds
the outline and is extruded. The profile is then drawn on the mirror's end cap
(`DocEdit::SetDrawnOn`). In the sketch, the corner that was at (0, 0) is named
at the image of (0, 4), and the one at (0, 4) at the image of (0, 0). The
walls keep the right names.

**What it needs.** The mirror's mark on its names, which N1 already asks for,
makes the move a rename that the edit respells. The respelling then has to
turn each such pair round, for a loop of any number of sides, or the two-sided
one swaps again.

P2: it takes a loop of two sides, a mirror, a selected corner, and a profile
moved from the one body to the other.

---
id: a-split-calls-a-whole-face-a-piece-in-one-facing
kind: issue
title: A split calls a face that it left whole a piece of itself, in one facing of its plane
status: open
opened: 2026-12-26
priority: P1
cost: E
---


**The fault.** A face of the part that touches the split's plane along one
of its own edges, and lies wholly on one side, keeps its name in one facing
of the plane. In the other facing it is `SplitFragment { parent }`, a piece
of itself, although the split took nothing from it. N1 says that an operation
passes on the names of what it keeps, and NS1 that no name turns on the
plane's facing, so the first name is the right one.

**A scene that builds.** A bar with two posts under it, one behind the other,
split through the corner line that the posts share: five faces of the two
halves differ so
(`a_line_along_two_inside_corners` in
`crates/editor-core/tests/a_split_names_alike_whichever_way_its_plane_faces.rs`;
three more tests there have such faces). It is common: 174 of 848 random
unions of blocks, split both ways by a slanted plane, have one, and it is the
only way in which the two facings' names differ there. Found by the review of
PR 11503, which did not cause it.

**What it costs.** An author puts a split in before a reader, and a selection
of a face that the cut never touched stops resolving, in one of the plane's
two facings. The loss is loud: the name is gone, and no other face takes it.

**Where.** `name_split_faces` in `crates/editor-core/src/names/emit_topo.rs`
passes a face on under its own name only if `SplitNaming::face_fragments` has
no row of its root. These faces have one in one facing. Why the split writes
that row was not looked into.

**Lean.** A face is whole where it is the only one, over both halves, that
descends from its root: name it as an uncut one. Then drop the reading of it
that `rows` makes in the test above, which is what keeps that test green.

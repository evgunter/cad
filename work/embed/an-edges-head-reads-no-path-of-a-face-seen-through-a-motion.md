---
id: an-edges-head-reads-no-path-of-a-face-seen-through-a-motion
kind: issue
title: An edge's head reads no path of a face whose window is seen through a motion, so there it ends at its vertex's reach
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the review of PR 9999, by reading.

**What happens.** An edge's head is read by a path of the face's chart (`piece_within`, `crates/topo/src/clearance/part_distance.rs`). Where the face's window is seen through a motion (`FaceRead::posed`), its carrier stands in its own frame and the edge in the posed one, so no path is read (`RegionMemo::path`, `crates/topo/src/clearance.rs`), and the head is left to the vertices' and edges' strata. No foot is searched there, for a path or for a guess (`Feet::guessed`), so how far the head's end stands from the face is not known from below, and its stop is named `Past` and never `Leave` (`Feet::off_face`). The readings from below stand down the same way (`RegionMemo::free`, `RegionMemo::side`).

**What it costs once the rest ask is wired.** Nothing today. The asks are put to two faces of one body that share an edge or a vertex, and two sides of one body are in one frame (`Side::windows_at`). Were such a pair ever asked through a motion, a head that leaves over the face's interior would stop at its vertex's reach, inside the band, at every sine that is not small, and a valid body would refuse.

**What would mend it.** Take the edge into the face's own frame by the motion's inverse, and read the path there.

---
id: tier-3-asks-for-an-edge-on-a-faces-two-ends-and-not-for-the-edge
kind: issue
title: Where an edge lies on a face and only its ends are met, tier 3 asks for the two ends' records and not the edge's, so a caller who records what it was asked for is refused
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**What happens.** A prism over a slab, with an arm whose tip comes down on
the slab's top (`tip_on_a_slab`, `crates/topo/src/loop_crossing_rows.rs`). The
tip's whole vertical edge lies on the slab's top face. Each end of it is a
vertex inside an edge of that face.

1. With nothing recorded, the at-rest gate refuses `UnrecordedContact` twice:
   the two ends, each a vertex on an edge. It says nothing of the edge.
2. A caller who records those two is refused `EmbeddingUncertified`,
   `TangencyUnread` at the tip along that edge. The words name a tangency, and
   no record.
3. With the edge recorded on the top face as well, the body finishes.

Step 3 was tried on every face of the body. On the slab's top it finishes. On
the two faces the edge bounds, the record is not accepted (`Incident`). On
every other face it refuses `StaleContactDeclaration`.

**On main today the body finishes at step 2**, with the two ends recorded:
main's gate asks for the records of what tier 3 hands it, and does not ask the
embedding question.

**The refusal is right and the asking is short.** An edge lying on a face is a
longer touch than its two ends. Tier 3's self-meeting arm reads one face's
boundary at a time, here each cap's, so it finds the two ends. Its reading of
an edge along a face (`crates/topo/src/edge_in_corner.rs`) is at a corner of
the face, and neither end is one.

**What is owed.** Where both ends of an edge touch one face and the edge lies
on it, tier 3 asks for the edge's record on that face.

Pinned by `a_touch_is_the_gates_and_a_crossing_is_tier_3s`, which records the
ends alone and is refused, then all three and finishes. Found while merging
main into the gate (PR 10524).

---
id: a-corner-on-a-mated-edge-is-unproven-where-two-parts-are-glued
kind: issue
title: A union of two parts seated flush by a flag mate proves their faces one, and leaves their corners on the mated edge and a part's wall findings
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by `msolve/flag-pivot-structural`, whose door reads two walls through
a mated flag's edge as one (`crates/editor-core/src/coincide/mated.rs`).
`docs/DESIGN.md` `[coincidence.structural]` marks it *Not yet*, so it is P1
by default. Its effect was measured on the scenes below only.

**The scene.** A block stood on a base by a flag mate, flush in front, and
the two copies unioned
(`flag_and_pivot_structural.rs::a_union_of_a_flush_seat_glues_the_mates_faces`,
the base turned by typed spins). At rest the two carry no finding. The union
decides eight rows of its own:

| Row | Today |
|---|---|
| the seat, the flush walls | proven |
| a corner of one on the other's seat face (2) | proven, by the seat |
| a corner of the block on the base's rim, which is the mated edge (2) | **unproven**, over the budget |
| two rims crossing at a point, both in the seat's plane (2) | **unproven**, over the budget |

The same block on a plane mate leaves four of the last kind, so that kind is
older than the flag. The corner on the edge is the flag's own.

**Why.** `lies_on` (`coincide.rs`) lays a cell on a face and never on an
edge, and a `Meet` row is no rung's but the replay's at the deciding node,
which reads the placed copies.

**What would prove them.**
- *The corner on the edge.* `mated::against` reads a face against its part's
  flag. A corner reads there too: its two coordinates across the flag's line
  are what a slide keeps, and the edge's are the same two where the edge runs
  along the line.
- *The two rims.* Two lines in one plane meet wherever they are not
  parallel. Each rim lies in its part's seat face, and the mate makes the
  two faces' planes one.

**A part from another document.** A row that an operator decides over an
instance is not replayed (`Unreplayed::ThroughAPart`), and the walls are
read off the replay, so two instanced parts seated flush carry no finding at
rest and keep the walls' finding where a union reads them. The seat itself
proves, being the first rung's.

**A flag on an edge that a split made.** The wall a split made is the mate's
where the flag is the top *cut by* that wall. Read on the section's *edge*,
the same flag leaves the two walls a finding, over the door's budget, at rest
too (`a_part_split_or_rounded_later_keeps_what_its_flag_states`). Why the
edge's forms are the larger was not run down.

## Read 2026-12-26 (nothing run)

What stops a corner from being read by the mates' replay today, in
`coincide/mated.rs`, in the order a change would meet it:
1. `of` takes a row of exactly two cells. A `Meet` row can have more
   (`NamedCoincidence::meet` takes two or more), so its cells would have to be
   taken in pairs.
2. `against` returns `None` at once for any relation but `SameOriented` and
   `SameOpposite`.
3. `seen` resolves a cell only where it is a single face
   (`EntityKey::Face`), and answers with a carrier; a vertex or an edge has
   no answer there.
4. `one_plane` compares two normals and two offsets along them. The corner's
   test is another one: its offsets along the flag's `v` and `w` (the two
   directions across the line `u`), equal to the edge's.

The pairing itself (`held_on`, `beside` and the class walk in `of`) starts
from the copy that holds each cell, so it is likely reusable for a corner.

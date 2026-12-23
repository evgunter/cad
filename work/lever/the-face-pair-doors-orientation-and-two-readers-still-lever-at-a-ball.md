---
id: the-face-pair-doors-orientation-and-two-readers-still-lever-at-a-ball
kind: issue
title: the face-pair door's orientation and two readers beside it still lever at a ball
status: open
opened: 2026-12-22
---


Found by the review of the face-pair door (U1b, PR 9767), outside its
pass. The door now decides coincidence by its claims over each face's
region; three readings next to it still lever an angle at a ball, a
bound from above on where the faces reach.

## What

1. **The door's orientation.** `crates/topo/src/boolean/carrier_pair/verdict.rs:479`
   levers `carrier_orientation`'s cosine at the first face's reach
   (`reach.ball().lever()`), for every pair the claims leave one carrier
   or in band. The orientation is the one part of the verdict still
   read against a ball, and of the first face alone where a glue reads
   several.
2. **`one_record::region_bound`** (`crates/topo/src/one_record.rs:651`)
   holds a class by the carrier ladder's displacement bound over the
   face's cover ball (`geom_brep::carrier_eq::displacement_over`), the
   sum bound the door no longer uses.
3. **The editor's replay** (`crates/editor-core/src/coincide/replay.rs:485`,
   `:913`) levers a row's angular datum at `topo::boolean::carrier_pair_arm`,
   the ladder's arm over the ball of both faces, which the door no
   longer decides on: the replay and the kernel can judge one tilt on two
   arms.

## Done when

Each of the three reads its datum from below where it claims a definite
sign, or says in its doc why the ball is the right bound for it, with a
row that pins the choice.

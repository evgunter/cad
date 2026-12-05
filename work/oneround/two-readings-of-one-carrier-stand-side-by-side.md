---
id: two-readings-of-one-carrier-stand-side-by-side
kind: issue
title: Two readings of 'these faces are one carrier' stand side by side: the pair reading over both faces and the glue door's rule over each
status: open
opened: 2026-12-05
priority: P1
cost: M
---

Filed by the review of PR 8330 on 2026-12-05 and written up by the lane building `one-record-per-set-of-faces-is-built` (stage 1).

## The defect

Two readings of "these faces are one carrier" stand side by side, and they disagree on bodies that build.

- **The glue door decides a pair by the rule's reading.** `boolean::carrier_pair::zero_against`, over `record_reading::zero_against`, reads each face against the other's record over that face alone.
- **The pair reading over one ball round both faces still serves other readers.** `boolean::carrier_pair_decided` (`crates/topo/src/boolean/carrier_pair.rs:170`, through `verdict::read` and `seated_extent`) serves:
  - the circle guard inside `glue::decided_glue`: its `uncut` closure (`crates/topo/src/boolean/glue.rs:204`), which asks whether a face beside a glued rim is one carrier with the glued face, and through it the `own` closure, which reads the rim's own edges;
  - the public door `topo::boolean::carrier_pair_decided`, which rows and callers read as "the face-pair door".
- **Measured on one body.** `a_tool_on_a_face_a_hundred_deep_glues_where_the_pair_reading_reads_it_apart` (topo) asserts that `carrier_pair_decided` reads the slab's top and the tool's bottom `Apart`. It then asserts that every op glues them as a rest, on the slab's record. A reader that takes the public door's `Apart` as "not one carrier" disagrees with what the Boolean did.

## Fix

One reading of "one carrier". Either the guard's `uncut` and `own` and the public door read through the rule's reading (each face against the other's record over that face), or the ball reading is renamed for what it answers (two faces over one ball, a carrier pair's relation) and no reader takes it for the glue's question. Each converted reader gets a row.

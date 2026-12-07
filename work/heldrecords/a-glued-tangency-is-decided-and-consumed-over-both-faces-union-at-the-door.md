---
id: a-glued-tangency-is-decided-and-consumed-over-both-faces-union-at-the-door
kind: issue
title: A glued tangency is decided and consumed over both faces' union at the door, where the README reads a touch over the meet
status: closed
closed: 2026-12-07
opened: 2026-12-06
priority: P1
cost: M
refs: [8582]
---


Found by the meet build of PR 8476 (`heldrecords/held-tangency`,
2026-12-06), whose door audit stopped on it; dropped from that PR by
the HELDRECORDS orchestrator and filed here.

**The clause.** `crates/topo/README.md`, tier 3′ (`[ev]` PR 8582): "A
pair's number is read over the extent its verdict is used over … a
face–face tangency is read over the two faces' meet (the region both
can occupy), at the door that records it and at rest alike. A
coincidence … is read over their union." PR 8476 builds the at-rest
half: the census reads a face pair's touch once, over the meet
(`boolean::common_reach`, `boolean::tangent_pair_at_rest`). The door
half is this row.

**What the door does today.** `boolean::verify_distinct` decides a
glued tangency with `tangent_line(…, None, band)` and
`coaxial_circle_typed` → `coaxial_circle(…, None, band)`: the carriers
read across `carrier_pair::pair_extent`, the ball enclosing both faces
whole. `GluedPairs::build` stores that same ball as every declared
pair's consumed extent (`GluedPairs::consumed` / `reach_of`), Tangent
class included.

**Witness.** The rod leaning 0.1·ε rad on the plate whose y = 2 face
merges with a 298-long neighbour
(`crates/editor-core/tests/union_fold_face_face_touch.rs`,
`a_merged_face_far_longer_than_the_pair_holds_the_pass_s_line`). Read
across the merged face's union, the lean is a definite tilt; across
the meet it is tangent within the band. The fold step that hands on
the pass's line decides nothing of the carriers, so the union builds;
a door that decided the pair itself over the union would not glue it.

**Audit of what the door's verdict is used for** (`DistinctGlue::Tangent`,
2026-12-06):

- Used within the meet:
  - `boolean/mod.rs` `verify_glued_contacts`: `record_touch` over
    `(curve, overlap)`, where `overlap` is where both faces' extents
    along the locus meet; `tangent_row(margin)`; `TangentCert { kinds,
    curve }`.
  - `boolean/glue.rs` `unglued`: `parting` is
    `geom_brep::parting(a, b)`, a property of the two carriers with no
    extent in it, read only about a rim locus.
  - `boolean/mod.rs` `RimDoor` (the class only), and `tangent_loci` →
    `GlueVerdict::of_rows` (the locus as a fact).
- Used over the union: the declared pair's consumed extent
  (`GluedPairs::reach_of`, the `pair_extent` ball), at which the
  door's downstream readers re-read the glued tangency:
  - `boolean/insert.rs` `germ_dir` (about line 2669) re-reads
    `geom_brep::tangent_locus(&s_a, &s_b, reach_of(…))` for the line's
    direction;
  - `boolean/vtxfac.rs` (about line 1098) hands `reach_of(…)` to
    `sectors::tangent_lump`;
  - `boolean/recl.rs` (about lines 1750 and 2105) does the same.

**Owed.** The door's `tangent_line` / `coaxial_circle` sites take the
meet (`common_reach`), and `GluedPairs::build` gives Tangent-class
pairs the meet as their consumed extent, keeping `pair_extent` for
Rest, Continuation and Junction, so the four readers above read the
extent the verdict is used over. Measure the door's widened window
(a long-lever pair it now glues): a per-test verdict diff over topo,
sweep and editor-core with every moved Boolean verdict explained, and
a pinned door row where one long plate, no merge, meets a rod leaning
between ε/150 and ε/2.6 and the union mints and confirms the touch.

## 2026-12-07 — built (PR 8724, `heldrecords/glued-meet`)

The door's `tangent_line` and `coaxial_circle` read over `common_reach`
(now two-operand); `GluedPairs::build` stores the meet for a Tangent-class
pair and `pair_extent` for the rest; the fold step's given-circle guard
re-reads its parting over the same meet. The four readers re-read the
locus over the meet that gates their descent, at sites on the locus:
honest, and loud where a re-read disagrees. Pin:
`editor-core union_fold_face_face_touch::a_rod_leaning_on_one_long_plate_is_glued_over_the_faces_meet`
(one plate 300 long, no merge): ε/150 and ε/3.4 build at tier 3′ with
the record minted, ε/2.4 refuses typed; main builds only below ~ε/300.
Hosted per-test diff over topo, editor-core and sweep (slow set) at three
ε: one Boolean verdict moved, refused → built, GREEN's
`main-red-a-plane-nearly-through-a-torus-axis-escalates-at-half-five`.

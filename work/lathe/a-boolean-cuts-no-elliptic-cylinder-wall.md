---
id: a-boolean-cuts-no-elliptic-cylinder-wall
kind: issue
title: A Boolean and a split refuse to cut an elliptic cylinder's wall
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A plane's section with an elliptic cylinder is a section value
(`crates/geom-brep/src/pair_section.rs`), but two rosters keep the kind out:

- `boolean_arm_exists` (`crates/topo/src/boolean/reduce.rs`) refuses a pair
  whose elliptic face's box the other operand meets. A body clear of the
  wall unions with it and measures right
  (`crates/step-import/tests/an_elliptic_cylinder_crosses_the_wire.rs`).
- `splitting/classify.rs`'s carrier gate refuses a cutting plane.

Behind them, these arms of `crates/topo/src` read a round cylinder alone.
Each answers `None`, `false` or a default for the kind, and is quiet only
because the rosters keep the wall away. Opening one owes each a decision, an
arm or a typed refusal:

- `boolean/join.rs`: `kind_arm` (no arm), `cylinder_read` and `folds_back`
  (not a wall), `one_site_segments` (a closed conic that winds round it).
- `boolean/mod.rs`, `tangency_certifies_side`: a tangency along a rim gives no
  side.
- `boolean/node.rs`: `is_wall`, the pair kind's `of`, `bisector_datum`.
- `boolean/reduce.rs`: `one_approach_a_meeting`, and `curved_face_arm`'s
  factored crossing and its uncovered arc.
- `boolean/sectors.rs`: the lever's `of`, `same_construction`.
- `boolean/slit.rs`: `bend_across`, `disc_loop`, `conic_or_line_on`.
- `boolean/glue.rs`, `ruled`: a tangency glued along a ruling.
- `boolean/point_touch.rs`, `read`: no lane.
- `boolean/ops/interior_cuts.rs`: `cut_ins`, `cut_in`, `closing_meridians`.
- `chord_join.rs`: `section_reach` (unmeasured), `section_case`,
  `wall_section`, `wall_chart`.
- `ring_path.rs`, `Quadric::of`: no path, so `chord_join.rs`'s `rehome_rings`
  refuses.
- `link.rs`: `Round::of`, `RuledChord`'s `chord`, `on_carrier`.
- `cover.rs`, `face_ends`: no ends.
- `offset_axial.rs`, `surface_residual`: poison.
- `boolean/refusal_routes.rs`, `roots`: its last arm of each half names the
  undecided roots as a cone's.

**A touch of two walls, one of them elliptic, is no cover.** Two ovals can
touch along one ruling and cross along others, and `geom_brep::tangent_locus`
answers the touch alone. Its contract, that each carrier lies wholly on one
side of the other, does not hold for that arm, and says so. `reduce.rs`'s
declared-cover rung takes a verified tangency along a line for exactly that
(`GluedPairs::index`), so with the roster open it would drop the crossings.
The cover has to be refused for the pair, or the locus has to say whether the
sections meet again.

## Done when

A box subtracted from, united with and intersected with an elliptic post
across its wall matches its closed-form volume, as does the post split by a
square, a leaning and an axial plane. So do two oval posts that touch along one
ruling and cross along two.

**For whoever lands the cut** (from IMPORTGATE, 2026-12-27): an oval hole
is then a body of ours, and has to come back from our own STEP file. In a
flat wall, check it. In a spline wall it will refuse at import until
`crates/geom-brep/src/ssi/enclose.rs` has an enclosure for an elliptic
cylinder. Tried at 1e-9 and 1e-6: an imported oval post cut from a loft or
from a block refuses `CurvedPairUnsupported`, so nothing is lost today.

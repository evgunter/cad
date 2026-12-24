---
id: the-input-spelled-partings-arms-no-suite-reaches
kind: issue
title: The input-spelled parting row's arms no suite reaches: face lineage, crossed-edge pieces, the join's chords, the direct-view edge, the re-entry re-spells, and the curved-floor proof
status: open
opened: 2026-12-07
priority: P3
cost: M
refs: [the-partings-read-back-leaves-a-lineage-it-does-not-follow, editor-core-cannot-name-a-partings-result-cell-row]
---

Filed by `heldrecords/spell-parting` (PR 8687), from its dual review's
coverage probes (seat B killed the edge `root` walk and the divisions
walk in the rider files; seat A ran only the keel pin).

## What

The parting's input-spelled row has arms no suite reaches:

- **Face lineage** (`crates/topo/src/boolean/slit.rs` `part_riders`,
  `face_from.root(face)`): a rider read in a piece an earlier parting
  divided off. Seat B tried three poses; each refused upstream. This is
  `part_riders`' own `face_from` only: the join's fragment arm
  (`output_input_end`, `Descendants::fragments`) is reached, by
  `a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_refuses_there`
  and `a_keel_along_a_cylinder_floors_ruling_divides_its_face`, as is
  `part_riders`' `edge_from` chain (by
  `a_closed_rider_lying_in_a_face::a_rim_on_a_sphere_divides_its_face`
  and the keel pin).
- **Crossed-edge pieces** (`slit.rs` `divide`, `Division::minted`'s rows
  for each loop edge crossed): a rider that is a piece of a loop edge a
  division crossed.
- **The join's chords** (`crates/topo/src/boolean/ops.rs`
  `output_input_end`, `Descendants::along` read backwards) in a real
  Boolean; the unit row
  `join_row_rows::the_read_back_takes_each_mint_to_its_input_cell`
  checks the arm on a hand-built lineage only.
- **The direct-view edge arm** (`KeyView::Direct` in `output_input_end`):
  every parted edge the suites reach is operand B's (seat B: `EDGE_A`
  0/60).
- **The re-entry re-spells** of the now input-keyed row:
  `ops.rs` `respell_through_cuts` (a sphere cut-in's re-entry) and
  `crates/topo/src/boolean/material.rs` `respell` (the material path),
  each passing the row through `spell`.
- **`EdgeInFaceGap::MintedEdge`** (`slit.rs`, an edge the clone minted
  read lying in a face): no suite reaches it, and it is plausibly
  unreachable from operands at rest (three faces of the two operands
  meeting along one line); a witness, or an argument that closes it.
- **The curved-floor proof**: a `LineOnCurvedFace` or curved-floor
  `ArcOnFace` row (an edge × face `OnCarrier` pair) is proven only by the
  replay's margin identity at `Sym`
  (`crates/editor-core/src/coincide/replay.rs` `prove_row`'s fall-through:
  `carrier_verdict` reads face pairs only), and whether it discharges is
  unmeasured (seat A style 11, seat B NOTE-1).

## Owed

A witness per arm through the public doors, each pinning the row's
input cells (as `crates/sweep/tests/a_curved_keel_on_the_floor_builds_its_slit_form.rs`
`a_keel_across_the_floor_names_the_vs_keel_on_the_slabs_floor` does for
an arc on a plane), and for the last, a document whose curved-floor
parting row the door proves or names unproven with its reason.

Re-banded P2 → P3 (2026-12-24, tracker clean-up): unreached arms with no known failure are missing coverage.

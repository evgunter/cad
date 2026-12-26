---
id: the-cusp-edge-refusal-and-a-true-curved-record-through-a-split-are-pinned-nowhere
kind: issue
title: No row carries a true curved contact record through a split and reads which side holds it
status: open
opened: 2026-11-23
priority: P3
cost: E
---


Two properties that had rows on main and have none on PR 7124's head
(`embed/records`, 2026-11-23).

1. **A solid missing its cusp edges refuses** (`CuspEdgesMissing`).
   `a_solid_missing_its_cusp_edges_leaves_a_solid_in_its_bore_cleared`
   built one through `plate ∖ a rod tangent from inside`; that cut
   refuses now on the tangent record it wrote
   (`a-cut-by-a-rod-tangent-from-inside-records-its-material-crescent-as-a-tangent-contact`),
   so the test was deleted. The cut was the only door that builds a
   closed body missing its cusp edges. The kernel's sheet fixtures were
   tried in its place and answer an unrelated `CensusUndecidable`
   beside the cusp finding. Owed: a fixture that is a closed solid
   missing its cusp edges and nothing else.
2. **A true curved record carried by a split onto the side that holds
   it.** `crates/sweep/tests/a_carried_record_no_reading_covers.rs` on
   main carried a curved record through a split and pinned the side it
   landed on. The record it used has no touch behind it, and a gate
   refuses it now, so the rows that are back pin the refusals: a split
   keeping both cells refuses at its side's gate, a split dividing them
   refuses `Carry { Stale }`. No row carries a curved record that is
   true through a split and reads which side holds it; planar records
   have `one_record_carry` and `divided_cell_carry`. Owed: a body whose
   own door records a true curved touch (an arc resting on a face), cut
   by a plane that keeps both cells on one side.

## 2026-12-06 — property 1 is pinned again (`heldrecords/crescent`)

`sweep face_face_touch::a_solid_missing_its_cusp_edges_leaves_its_other_solid_pairs_read`:
the plate with the bore tangent to its face from inside, staged by the
void door (no edge on the line), and a cube resting on the plate's top
face. With no record the census reports `CuspEdgesMissing` on the
plate's face and the bore's wall and the cube's unrecorded rest; with
the rest recorded, `CuspEdgesMissing` alone. A cube in the bore is no
fixture: the census reads the bore's curved wall within its reach as
`CensusUndecidable { MayOverlap }` (measured). Property 2, the curved
record through a split, is still owed.

Re-banded P2 → P3 (2026-12-24, tracker clean-up): only property 2 is owed, and it is a missing pin on behaviour no one has seen fail.

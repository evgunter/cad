# Lane `heldrecords/crescent` — P1, a bore tangent from inside records its material crescent as a tangent contact

Row: `work/heldrecords/a-cut-by-a-rod-tangent-from-inside-records-its-material-crescent-as-a-tangent-contact.md` (P1, M), read in full. Also `work/heldrecords/the-cusp-edge-refusal-and-a-true-curved-record-through-a-split-are-pinned-nowhere.md` (P2, E): its first property (a solid missing its cusp edges refuses, and does not stop the census reading the other solid pairs) comes back with this fix, so restore that row here and close the cusp half of that row (leave its split half, or take it if cheap). `crates/topo/README.md` tier 3 (D1: cusp edges), `docs/DESIGN.md` D1.

Branch `heldrecords/crescent` off `origin/main`; PR base `main`.

Owed:
1. Trace where `topo::subtract` classes the plate's `y = 2` face and the bore's wall `Tangent` and records the pair, when the two faces bound material between them (a crescent). The record is false; find the decision that wrote it and fix it there, so no other door can write the same false record (sweep the class: which other doors record a face–face `Tangent` on a pair the census reads `Overlap`?).
2. Then the cut either builds the pinched body with its two cusp edges (D1 tier 3 owes them) or refuses typed for the missing edges. Ratified text decides which: if it does not, that is a fork; stop and report.
3. `sweep face_face_touch::a_bore_tangent_from_inside_refuses_on_the_tangent_record_its_cut_wrote` and `the_void_and_material_pinches_read_alike_at_every_pose` are rewritten to the new verdict at their three poses, at three ε.

Review tier: single FULL review (Opus this sitting).

Standing rules: `briefs/common.md` on this branch.

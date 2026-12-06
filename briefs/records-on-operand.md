# Lane `heldrecords/records-on-operand` — P1, the Boolean doors read records off the operand

Rows:
- `work/heldrecords/records-ride-beside-the-operand-at-the-boolean-doors.md` (P1, M), read in full: `BooleanInputs { records_a, records_b }` and `MemberInputs { records, rank }` carry records beside a finished operand that already holds them; a caller can hand fewer. Owed: the op reads each operand's records off the operand (`FinishedBody::records`); the structs keep only what is not the operand's (a member's rank) or go. The slow set's `three_solids_on_one_line` spells an uncarried fold on purpose and needs a spelling of its own (if "an operand with its records dropped" is still a thing a caller may ask for, it is a method on the body that says so, not a default struct).
- `work/heldrecords/a-ringed-walls-pocketed-pair-against-the-plate-holds-its-line-contact-unrecorded.md` (P1, M): its test's `joined` helper drops the union's records. After the change above it cannot; re-measure `sweep::all a_pierce_held_in_a_curved_face::a_ringed_wall_holding_the_pierce_builds_either_operand_first_and_pocketed_last` and either close the row as covered (the record survives the pocketing subtract and the plate union) or trace the op that drops it and fix it if it is in the carry, or file the remainder on the row.

Branch `heldrecords/records-on-operand` off `origin/main`; PR base `main`. This is a public signature change: re-spell every caller including `demos/tour`, `demos/wild`, `tools/*`, the Python bindings (`scripts/doc-gate.sh --print-roots` lists the roots), and run clippy in each demo root before pushing (discipline §2).

Review tier: single FULL review (Opus this sitting).

Standing rules: `briefs/common.md` on this branch.

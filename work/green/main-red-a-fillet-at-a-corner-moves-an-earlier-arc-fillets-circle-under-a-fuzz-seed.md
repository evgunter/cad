---
id: main-red-a-fillet-at-a-corner-moves-an-earlier-arc-fillets-circle-under-a-fuzz-seed
kind: issue
title: main red: chain_shape_random's a_fillet_at_a_corner_renames_no_other_steps_piece moves an earlier arc fillet's circle under seed 0xb0981131579df47c
status: open
opened: 2026-12-19
priority: P2
cost: M
---

Found in BOXFINISH line-pair's hosted run 50533812022 (PR 9083,
kernel job, default ε), whose fuzz drew the seed. It reproduces on
`origin/main` at `6629bfb3b6` with the line-pair change absent, so it
is main's.

## What

`profile`'s `chain_shape_random::a_fillet_at_a_corner_renames_no_other_steps_piece`
(`crates/profile/tests/chain_shape_random.rs:1572`), with
`CAD_FUZZ_SEED=0xb0981131579df47c CAD_FUZZ_EFFORT=1`:

    with the corner at step 3 filleted (Path), step 0's arc lies on
    Circle((1.150951769786301, -5.217381999592127), 0.528439268624429),
    and before it Some(Circle((2.527790727792908, -4.067648010091031),
    0.528439268624429))

Step 0 is an `ArcFillet` (`Center { c: (-1, -4), winding: Ccw, … }`):
rounding a later corner moved the circle an earlier step's arc lies
on, which the row says no fillet insertion does. Not yet read: whether
the earlier arc fillet's resolution reads the corner's leg (so the
move is a real dependence the row should allow), or the insertion
re-resolves it wrongly.


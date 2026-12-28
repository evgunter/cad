---
id: an-elbows-rims-row-fails-where-its-draw-holds-no-turn-or-no-fold
kind: issue
title: A fuzz row on an elbow's rims fails at the seeds whose forty cases hold no turned rim, or no fold
status: open
opened: 2026-12-26
---


`crates/sweep/tests/a_lofts_turns_against_its_slices.rs:796`,
`an_elbows_rims_turn_where_its_chords_leave_the_caps` (slow set), asks at its
end that its 40 random elbows held at least one turned rim and one fold. Two of
nine seeds did not (2026-12-26, default ε, local):

- `CAD_FUZZ_SEED=0xd92f35ceb8789e6e`: `8 turned, 0 folds`
- `CAD_FUZZ_SEED=0xaa77024e2c93beeb`: `0 turned, 5 folds`

No elbow was read wrong: each case's own assertions passed, and the last line
alone is red. Two fixed cases, one that turns and one that folds, run beside
the random ones would hold what that line asks.

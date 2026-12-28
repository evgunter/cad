---
id: topo-probe-rows-print-verdicts-and-assert-none
kind: issue
title: Six topo probe rows print kernel verdicts and assert none of them
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

Six `#[test]` rows of `topo`'s `all` binary, none of them `#[ignore]`d,
print what the kernel answered and assert nothing about it. Found by
reading; not run, so no answer is quoted here. Each still reds on a
panic in a fixture builder or on an `unwrap`, and on nothing else: every
verdict they were written to show can change with the suite green.

- `bool4r2_base_probe::base_verdicts`
  (`crates/topo/tests/bool4r2_base_probe.rs:157`): ten
  `validate_pseudomanifold` verdicts through `report`, which only
  `println!`s.
- `bool4r2_probes::the_straddle_declared_as_far_as_the_vocabulary_reaches`
  (`crates/topo/tests/bool4r2_probes.rs:135`): its doc says the residue
  "is the door's whole verdict", and `kinds` is computed and printed. Its
  one check is that the undeclared touches refuse, which is setup. An
  `Ok(())` residue, a certified interference, would be green. The file's
  header says each row "pins what the tree actually does", which this one
  does not.
- `r1_mate5_probe::probe4_declines_on_decidable_geometry_are_reachable_and_typed`
  (`crates/topo/tests/r1_mate5_probe.rs:209`): the name states a claim
  (the declines are reachable, and typed) and the two verdicts are
  printed.
- `r1_mate5_probe::probe6_what_the_units_own_tilt_row_actually_answers`
  (`crates/topo/tests/r1_mate5_probe.rs:257`): seven verdicts printed.
- `r1_mate8_probes::r1_the_four_cells_of_the_table`
  (`crates/topo/tests/r1_mate8_probes.rs:74`): the four cells printed.
  `negative-backing-rows-stay-green-with-the-region-door-gone` lists this
  row among those that assert a pair backs no crossing. It asserts
  nothing, so a positive twin does not repair it.
- `r2_probes::r2_diag_mintable_tilts`
  (`crates/topo/tests/r2_probes.rs:229`): 76 fixtures built under
  `catch_unwind`, whose panics are printed too, so this row cannot red
  even where every fixture fails to build.

One arm of a seventh row has the same gap:
`bool4r2_base_probe::base_vertex_straddle` asserts the undeclared
refusal and only prints the declared verdict.

`r2-union-wall-probe-only-prints` and
`mate6r1-shared-has-eleven-tests-and-no-assertions` are the same shape
in other crates.

## What a unit here owes

A decision per row: an assertion over the printed answer, or retirement
naming the row that owns the claim. `r2_diag_mintable_tilts` is a
diagnostic, so `#[ignore]` with its run command fits it, as the other
hand-run probes of this directory are marked.

`bool4r2_base_probe` was written to run at an old merge base beside the
head, by its own header, and several of its fixtures have an asserting
row in `bool4r2_probes`, so retirement is the likely answer there. Check
each of its ten fixtures for its twin first; that was not done here.

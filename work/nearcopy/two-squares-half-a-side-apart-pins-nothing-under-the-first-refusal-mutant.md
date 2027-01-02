---
id: two-squares-half-a-side-apart-pins-nothing-under-the-first-refusal-mutant
kind: issue
title: two_squares_half_a_side_apart_meet_their_operand_again passes under the first-refusal mutant, so nothing pins beside_edges' ladder
status: open
opened: 2026-12-28
priority: P4
cost: E
---


Found by VIGIL's daily check of 2026-12-27, in four runs of
`scripts/any-first-mutant.sh` at main 143a3f8b82d (hosted run 52219177886 and one
box, the old script and PR 11979's alike). The nightly's own job lost its runner
on 12-26 and 12-27, so no nightly has said this yet.

`beside_edges` (`crates/topo/src/boolean/shell_witness.rs`, since PR 11872)
climbs with `climb_agreeing` and names
`a_result_meets_its_own_operand_again::two_squares_half_a_side_apart_meet_their_operand_again`
as its pin. With that ladder refusing at its first kept reading, the test still
passes. So in its pose no edge beside the shell is read in band ahead of one that
answers, or the refusal is made up for elsewhere. Which was not looked into.

**Done when** the site has a pin that goes red under the mutant, or its marker
says why none can.

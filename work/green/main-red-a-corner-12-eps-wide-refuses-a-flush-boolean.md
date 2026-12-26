---
id: main-red-a-corner-12-eps-wide-refuses-a-flush-boolean
kind: issue
title: Main red (slow set): a flush Boolean refuses on the pieces of a corner 12 ε wide
status: open
opened: 2026-12-26
---

`sweep::all a_section_a_few_eps_wide_is_cut::the_pieces_of_a_corner_12_eps_wide_hold`
(`crates/sweep/tests/a_section_a_few_eps_wide_is_cut.rs:276`) is red on clean main `520274d0ec5` (hosted, slow set, ε 1e-9; run 51973129117):
"Corner, 12 eps wide: a flush Boolean refuses". The panic does not print the
refusal.

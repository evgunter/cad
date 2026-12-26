---
id: main-red-a-rod-cut-across-it-leaves-a-box-reading-on-a-point-ladder
kind: issue
title: Main red: a rod cut by a cylinder across it panics in the ladder, a point ladder's rung left a reading over a box (sweep slow set)
status: open
opened: 2026-12-26
---


`sweep::all a_body_on_a_rods_cap_glues_as_its_rim_reads::a_rod_cut_by_a_cylinder_across_it_glues_a_junction_on_its_cap`
(slow set) is red on main at `419a6238219`, ε 1e-9, about 14 s alone. It panics at `crates/geom-core/src/ladder.rs:957`:
"a point ladder's rung left a reading over a box (climb_agreeing says what T owes)".

Not bisected. Found by SPLICE's span-lies lane, whose branch fails the same way.

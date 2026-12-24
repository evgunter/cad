---
id: main-red-a-cone-over-a-bump-claims-its-loop-essential-on-the-cone
kind: issue
title: Main red: a cone over a bump reads its one loop as essential on the cone, and the row says it claims neither
status: open
opened: 2026-12-24
priority: P1
cost: E
---


`boolean::section_cert::section_cert_rows::a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis`
fails on main at `197e982e43b` at ε 1e-6, 1e-9 and 1e-12, run alone. It is
in the slow set, so no pull request runs it unless it edits the row.

It stops at `crates/topo/src/boolean/section_cert_rows.rs:573`
(`!part.essential_f && !part.essential_g`): the section comes back as one
loop, single, reaching no side, with `essential_f: true` on the cone. The
row's doc says that a spline pair's arm does not read whether the loop is
essential on the cone, so it claims it on neither. The loop does run round
the cone's axis, so the claim itself is true: either the arm reads it now
and the row trails, or the arm claims what it has not read. Which one was
not looked into. No commit was bisected.

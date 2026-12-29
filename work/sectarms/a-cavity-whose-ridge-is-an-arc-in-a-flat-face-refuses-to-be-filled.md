---
id: a-cavity-whose-ridge-is-an-arc-in-a-flat-face-refuses-to-be-filled
kind: issue
title: A cavity whose ridge is an arc or a ring lying in a flat face refuses CurvedPierceUnsupported when its own tool fills it again
status: open
opened: 2026-12-29
priority: P1
cost: M
---

A tool revolved about `y` from the section (1, 0), (3, 0), (2, 2), and a block
±4, ±2, ±4: the tool's ridge is a ring in the block's face `y` = 2. The cut
builds, and (block less tool) ∪ tool refuses `CurvedPierceUnsupported` in either
order, at ε 1e-9, 1.37e-12 and 1e-6. The same where the tool turns by 90° or by
180° only, where the block is a cylinder of radius 4 on the same axis, and where
the ridge is a ring round that cylinder's wall (section (3, −1), (4, 0), (3, 1)).

A ridge that is a straight edge is filled again
(`crates/topo/src/boolean/join.rs`, `lies_in_a_gap`), between round walls as
well. The ring refuses earlier, where the tool's arc is met with the
slit's on the same circle, and no section loop is reached. Not traced further.

On main 8fec954095c as well. The cut body of the 90° and the 180° tool passes at
rest and does not mesh (`TrimLoopOrientation`).

Pinned by `a_cavity_with_a_ridge_in_a_face_is_filled_again::a_ring_ridge_in_a_flat_face_refuses_by_name`,
which turns into a row that the refill builds.

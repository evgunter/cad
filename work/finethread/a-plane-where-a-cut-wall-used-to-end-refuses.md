---
id: a-plane-where-a-cut-wall-used-to-end-refuses
kind: issue
title: A plane near the height where a cut thread used to end refuses, though the wall there is gone
status: closed
closed: 2027-01-02
opened: 2026-12-26
priority: P2
cost: M
---

`geom_brep::screw_stand::screw_stand` reads the whole of a stored wall and
not the part of it that a face keeps. A cut thread's wall keeps its chart
and its whole rise, so the heights where it used to end are still read as
ends. A block 5 ε past the end that a cut took off, 0.6 mm clear of what is
left, refuses (`BooleanError::Escalated`, `BooleanDecision::ScrewStand`),
and the message names a wall that is no longer there. No body is wrong.

It is rare: the plane has to stand between ε and 10 ε of the old height.

**Why it is not read at the gate alone.** The operand gate
(`crates/topo/src/boolean/reduce.rs`, `first_unsupported_pair`), the pair's
section, the chord and the dismissal of an edge each ask the same reading of
the same two surfaces. A gate that let the pair through by the face's own
rows would hand it to a section that refuses it. So the rows that a face
keeps have to reach all four, or the wall has to be stored cut to what its
face keeps.

## Done when

The block above takes nothing and says so, with no report of a general
route, and a plane within the band of the height where the face itself ends
still refuses.

## Closed

A face's region takes its heights from its own boundary
(`geom_brep::screw_stand::screw_cover`), so the gate, the sweep and the section
walk part the block from what is left of the wall, whatever the surfaces' own
reading says (`crates/sweep/tests/a_part_beside_a_thread.rs`,
`a_block_where_a_cut_thread_used_to_end_takes_nothing`).

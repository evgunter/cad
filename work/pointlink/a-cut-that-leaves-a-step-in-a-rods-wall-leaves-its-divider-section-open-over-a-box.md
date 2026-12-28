---
id: a-cut-that-leaves-a-step-in-a-rods-wall-leaves-its-divider-section-open-over-a-box
kind: issue
title: A cut that leaves a step in a rod's wall leaves its divider section open over a box, so a stepped rod under a bell does not certify
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found driving a stepped rod under a bell (2026-12-26).

**The pose.** A rod of radius 1 about `y`, from `deep = -2 ± 1e-6` up to `4.2e-5`, less all over `y = 0`
for the turn `(0, 2π − 1.9)`, less all over `y = −0.2` for `(0, 0.35)` and for `(−0.5, 0)`. A part turn
of a bell, 0.7 of a radian, stands on it.

**What is open.** Over the box, at ε 1e-9, the three cuts leave
`topo::SectorUnaskedRead::DividerSection` (`section_span`'s reading in
`crates/topo/src/boolean/sectors.rs`) open four times. The union with the bell leaves nothing open. At
±1e-9 that reading is decided, and `geom_brep::SpanRead::EndChord` is open ten times instead, in the cuts.

**What it costs.** The document drives to no certified leaf in one: `Budget { Leaves }`, undecided.
Which node stopped it was not matched to the cuts by name.

A divider left without its section is read by the charged reading (the reading's own doc), so the answer
may stand on nothing that is open. Whether it should then be superseded is the question here.

The document and the boxed build are on `boxfinish/probe-stepped-bell`
(`a_stepped_rod_and_a_bell_certify_in_one_leaf`, `probe_stepped`), never to be merged.

**Closes when** that document certifies in one leaf at ±1e-6.

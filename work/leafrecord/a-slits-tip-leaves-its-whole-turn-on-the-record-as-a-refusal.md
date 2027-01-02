---
id: a-slits-tip-leaves-its-whole-turn-on-the-record-as-a-refusal
kind: issue
title: A slit's tip leaves its whole turn on the record as a refusal, behind splits and Booleans that build
status: open
opened: 2026-12-28
priority: P2
cost: E
---


Found by the search that the review of PR 11973 asked for (2026-12-28), ε 1e-9, at `f64`, on main as of f477e17e86f. It is the
fault of `boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box` in another place.

A corner at a slit's tip has its two bounds along one ray. The straight rung (`geom_brep::SectorRead::Straight`, and
`topo::ApexSectorRead::Window` at a cone's apex) asks their turn to be nonzero, refuses, and `reads_slit_tip_turn`
(`crates/geom-brep/src/sector_shape.rs`) reads the rejected zero as the answer, a whole turn. The refusal stays on the
record. A leaf with an open question does not certify, so by that no box over such a body can.

**By run**, over the operations that build in the rows of
`crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs` and
`crates/topo/tests/a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs`:

| Left open, a rejected zero | Operations |
|---|---|
| `SectorRead::Straight`, once | 60 |
| `SectorRead::Straight`, twice | 4 |
| `SectorRead::Straight`, five times | 27 |
| `ApexSectorRead::Window`, once | 53 |
| nothing | 67 |

**Not run**: `refused` in `crates/topo/src/ring_path.rs`, whose `zero_or` reads a rejected zero as a piece that runs along a
plane. Whether an escalation of it stays behind an answer is not known.

## Done when

The two readings decide their zero and hand it on as the answer, as `star::order::OneLine` does, and a box over a body
with a slit takes its members' whole records with nothing open.

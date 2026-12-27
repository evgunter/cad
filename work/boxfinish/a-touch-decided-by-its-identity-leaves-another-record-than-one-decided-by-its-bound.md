---
id: a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound
kind: issue
title: A touch decided by its identity leaves another record than one decided by its bound, so a leaf parts from its nominal at a tangent edge
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
refs: [a-contact-reads-mixed-by-how-its-cover-was-cut]
---

**Measured, 2026-12-26.** A 3 m square, its corner `(3, 3)` a tangent arc of
1 m ± h, extruded 1 m; ε 1e-9. Over the box the extrude builds with nothing open,
and from h = 1e-5 up the drive refuses the leaf as `Parted`; at 5e-6 it certifies
whole. The two records first differ where the wall of the arc meets a flat side:

| run | the steps there |
|---|---|
| the `f64` witness | `ContactRead::Touch` Zero, `ReachRead::FoldBinds` Positive, `ContactRead::Touch` Zero |
| the leaf | `ReachRead::FoldBinds` Positive, `ContactRead::Touch` Zero |

Only the first difference was read; the witness's record is two steps longer in
all.

**Why, by reading.** `bound_or_identity` (`crates/geom-brep/src/contact.rs`)
answers one question in one of two ways and keeps the way on the record. The
bound decides at the reach's bound from below, and where that is Zero again at its
bound from above (`decide_at_reach`). The form's identity is asked where the bound
does not decide, and decides once, levered from above. At a point the bound
always decides. Over a box it does up to a width, and past that the identity
alone. Both answer Zero, at every member, and no body differs.

`a-contact-reads-mixed-by-how-its-cover-was-cut` has a sibling, a touch's record
turning on which factor decided it, along a cone's ruling.

**Done when** the document certifies at ± 1e-3 with a row, and no touch that is
decided leaves the way it was on the record.

## Closed (2026-12-26)

**No touch leaves the way it was decided on the record.** A touch is one question
whose record is its answer (`contact.rs` `touch`), and the weighing of a fold's arm
leaves its record with the rest.

**The document certifies whole at ± 1e-3**, by
`crates/editor-core/tests/a_tangent_arc_whose_radius_has_a_tolerance_builds_over_its_box.rs`.
Its arc's split is read on the side its end was decided on
(`profile`'s `sugar::split_half_tan_on_side`), without which the extrude refuses the
arc's edge on `CertifyRead::MappedSource` from ± 1e-5 up.

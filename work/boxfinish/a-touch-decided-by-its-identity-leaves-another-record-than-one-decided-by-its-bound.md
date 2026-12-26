---
id: a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound
kind: issue
title: A touch decided by its identity leaves another record than one decided by its bound, so a leaf parts from its nominal at a tangent edge
status: open
opened: 2026-12-26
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

## What is done, and what is left (2026-12-26)

**No touch leaves the way it was decided on the record.** A touch is one question
whose record is its answer (`contact.rs` `touch`), and the weighing of a fold's arm
leaves its record with the rest. A round typed as a fillet certifies at ± 1 mm
(`crates/editor-core/tests/a_corner_rounded_to_a_tolerance_certifies_over_its_box.rs`).

**The document measured above does not certify at ± 1e-3 yet**, and does not reach
its touches there: from ± 1e-5 up the extrude refuses its arc's edge on
`CertifyRead::MappedSource`. The arc's sweep is read from a chord whose length is
rooted beside components with a decided side, so the edge's reading holds
`|r| − r`. PR 11301 reads the split on that side, and closes this row with a row
that holds the document.

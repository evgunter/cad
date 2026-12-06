---
id: a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate
kind: issue
title: A cell the class reading holds at the edge of the zero band can escalate the moved edge's certificate, which then refuses with the kernel-defect wording
status: open
opened: 2026-12-06
priority: P3
cost: E
---

Found by the TOPO class-read lane (branch `topo/glued-class-read`, 2026-12-06) while building the gating rows of `a-merge-flattens-interior-vertices-it-never-re-reads`.

The class reading (`one_record::mint` → `worst_cell` in `crates/topo/src/one_record.rs`) reads each moved cell's residual against a record as one `f64` value at the merge's band. `Body::one_record` then certifies each moved boundary edge on the kept record, and that certificate reads the same quantity as an interval enclosure. Where a cell stands at ε to within rounding, the value can read Zero while the enclosure straddles ε, so the act refuses with `OneRecordUncertified` and the kernel-defect ending the reading was meant to make true by construction.

**Reproduced:** the wall fixture of `crates/topo/tests/a_glued_class_is_read_whole.rs` with `half_dome(5, 0.1)` (offsets 0, 0, −0.1, −0.3, −0.6, −1.0, −1.5 ε). The second strip's record holds the far end at 1.0ε exactly, the reading keeps it, and the merge refuses: "edge …'s description does not certify: the analytic Intersection's rung-3 certificate refused — limb 2 … enclosure [9.999999999999992e-10, 1.0000000000000009e-9] cannot be classified … this is a kernel defect".

The geometry is a knife edge, but the ending is wrong. One way to fix it: read the class at the enclosure the certificate reads, or treat a cell that reads Zero only within rounding of ε as not holding. `crate::held::Held::check` faces the same split between a value read and an enclosure.

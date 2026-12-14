---
id: a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate
kind: issue
title: A cell the class reading holds at the edge of the zero band can escalate the moved edge's certificate, which then refuses with the kernel-defect wording
status: closed
opened: 2026-12-06
priority: P1
cost: E
closed: 2026-12-11
---

Found by the TOPO class-read lane (branch `topo/glued-class-read`, 2026-12-06) while building the gating rows of `a-merge-flattens-interior-vertices-it-never-re-reads`.

The class reading (`one_record::mint` → `worst_cell` in `crates/topo/src/one_record.rs`) reads each moved cell's residual against a record as one `f64` value at the merge's band. `Body::one_record` then certifies each moved boundary edge on the kept record, and that certificate reads the same quantity as an interval enclosure. Where a cell stands at ε to within rounding, the value can read Zero while the enclosure straddles ε, so the act refuses with `OneRecordUncertified` and the kernel-defect ending the reading was meant to make true by construction.

**Reproduced:** the wall fixture of `crates/topo/tests/a_glued_class_is_read_whole.rs` with `half_dome(5, 0.1)` (offsets 0, 0, −0.1, −0.3, −0.6, −1.0, −1.5 ε). The second strip's record holds the far end at 1.0ε exactly, the reading keeps it, and the merge refuses: "edge …'s description does not certify: the analytic Intersection's rung-3 certificate refused — limb 2 … enclosure [9.999999999999992e-10, 1.0000000000000009e-9] cannot be classified … this is a kernel defect".

The geometry is a knife edge, but the ending is wrong. One way to fix it: read the class at the enclosure the certificate reads, or treat a cell that reads Zero only within rounding of ε as not holding. `crate::held::Held::check` faces the same split between a value read and an enclosure.

**Raised to P1** (PR 8550's review fix pass, 2026-12-09). Both reviews found the kernel-defect wording reachable on valid input through this path, which is the defect the class reading was written to retire. Until the reading and the gate read with one instrument, `README.md` `[topo.one-record.act]` and the docs of `Body::one_record`, `MergeCoplanarError::OneRecordUncertified` and `BooleanError::OneRecordUncertified` say the two can disagree at the band's edge.

**A third path** (review R1 of PR 8550, executed there): `half_dome(4, 0.1)` at 1.0ε refuses neither as `OneRecordUncertified` nor as `ClassUnheld` but at the join: "the join of two edges meeting at a vertex on one curve refused (Escalated)". The same knife edge, read a third way. A fix should make the three agree: the class reading, the write gate, and the join's vertex reading.

## Fix (TOPO band-edge lane, branch `topo/band-edge-cert`, 2026-12-10)

The class reading now reads each moved cell with the gate's own instruments (`one_record::worst_cell`), each spelled once for the gate and the class (PR 8924's review fix pass):
- the residual at each vertex and at every certification sample of each certified edge (`attach::edge_sample_residuals`, which the re-chart's `edge_on_plane` reads too);
- a carried edge's stored witness;
- each certified edge whole by `geom_brep::edge_operand`, the edge certificate's reading of one operand (`analytic_edge_limbs`, `analytic_rung3` and `tangent_witness_limb` call it). Within is Zero, Off is definite, Gap is in band, and a limit is `ClassUnread::EdgeUnread` (new).

The description reading is unchanged. `half_dome(5, 0.1)` and `half_dome(6, 0.1)` no longer refuse `OneRecordUncertified` at any ε. The second strip's far edge reads in the reader's gap, so its record does not hold, and the wall merges onto the next record that does. The hedged texts are returned to the claim; it is scoped to the readings the class takes.

**The third path is a different defect.** The class and the gate agree on `half_dome(4, 0.1)`. The merge's planar join then mints a chord through a vertex standing exactly ε off and re-decides it: filed as `work/topo/a-merges-planar-join-re-reads-a-held-vertex-through-the-chord-it-mints.md`. The gate limbs the class does not take are filed as `work/topo/the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs.md`.

**Left at review on PR 8924** (its review, 2026-12-11). This row asked for all three readings to agree: the class, the gate, and the join. PR 8924 makes the class and the gate agree. The join's minted-chord reading is split to the P2 row `a-merges-planar-join-re-reads-a-held-vertex-through-the-chord-it-mints`, and `half_dome(4, 0.1)` still refuses there at 1e-9 and 1e-12. Whether this row closes on PR 8924 or waits for the P2 is the orchestrator's call at merge.

## Closed 2026-12-11

PR 8924 merged at dcddfa55af (single Opus FULL review, fix pass done). The class reading now reads each moved cell with the gate's own named readers (`geom_brep::edge_operand`, `attach::edge_sample_residuals`), so a record it holds is one the gate certifies; the half-dome grid at three ε never refuses `OneRecordUncertified`. The third reading this row named, the merge's planar join re-reading a held vertex through the chord it mints, is its own defect: `a-merges-planar-join-re-reads-a-held-vertex-through-the-chord-it-mints` (P2). Also filed: `the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs` (P3), `the-class-readings-residual-samples-have-no-row-that-needs-them` (P3).

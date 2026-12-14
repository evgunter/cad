---
id: a-kernel-limit-on-a-joined-run-is-reported-as-the-other-operands-invalid-input
kind: issue
title: spline_verdict maps a searched crossing's Unsupported refusal to BooleanError::InvalidInput on the other operand, laying the kernel's own limit on the input
status: open
opened: 2026-12-14
priority: P3
refs: [9147, boolean-refusal-operand-field-means-two-things]
---


Filed by PR 9147's second delta pass (SCALAR), 2026-12-14, on both re-reads of `900679ed4`. Related to `work/cleavetail/boolean-refusal-operand-field-means-two-things.md`, not the same: that row is about what the operand field means across `BooleanError`, and this one is about one mapping that names an operand for a kernel limit.

**What.** `topo` `boolean/reduce.rs` `spline_verdict` maps a searched crossing's `CrossWhy::Method { fault: MeetFault::Unsupported { pose } }` to `BooleanError::InvalidInput { operand: x_is.other(), what: pose }`. The face reading answers `Unsupported` for a joined end's meeting whose run it cannot read through the trim (`face_reading.rs` `RUN_ACROSS_THE_TRIM`). That is the kernel's own limit, not a fault of the other operand's data, but the error names the other operand as invalid input.

**Evidence.** Review r1's offset row `end_rule_rows::r1_a_joined_end_through_the_trim_keeps_its_pierce_wherever_the_part_stands` reads, at `y = 1, 3, 10, 100, 400`:

    Err(InvalidInput { operand: B, what: "a span end's meeting by a run on the carrier that the face may hold past the end's stretch" })

That is a shallow crossing's joined band bracket straddling the trim edge (PR 9147). The mapping predates PR 9147. The parity-guard instance of the same arm (`work/inside/the-face-door-walks-parity-guard-blames-the-other-operand.md`) was fixed by routing that refusal to a kernel fault. This arm still maps every `Unsupported` to `InvalidInput`.

**What would close it.** Name the kernel's limit as one: `SplineCrossingUnsettled` with a fault that says it, or a kernel-limit variant that names no operand. The user text then says that the crossing could not be read through the face's trim.

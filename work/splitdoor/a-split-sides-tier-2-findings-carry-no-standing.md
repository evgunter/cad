---
id: a-split-sides-tier-2-findings-carry-no-standing
kind: issue
title: SplitFinishError::ResultInvalid holds a side's validator findings in a possibly empty Vec with no standing, where the Boolean's gate reads them through NotFinished::refusal
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Filed 2026-12-05 by the EMBEDCORNER gate-standing lane, from the second review of PR 8269 (S11, `review/gate-standing.md` on `embedcorner/review-gate-standing-2`). Filed here because `crates/topo/src/splitting/` is this program's territory.

## Finding

PR 8269 gives the Boolean's gate refusal a standing read off its findings: `BooleanError::ResultInvalid { findings: NotFinished }` stands as `NotFinished::refusal` reads (`crates/topo/src/finish.rs`), each finding as its ending at rest reads (`ValidationError::refusal`, `crates/topo/src/validate.rs`).

The split door's sibling does not: `SplitFinishError::ResultInvalid { side, errors: Vec<ValidationError> }` (`crates/topo/src/splitting/finish.rs:1025`).

- Its `Vec` can be empty, which its `Display` renders with the defect ending (`splitting/finish.rs:1362`); `NotFinished` cannot be.
- It has no standing, so a caller cannot tell a side refused in band from a kernel fault.
- Witness: `crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs` (`the_seam_split_census_reads_no_side_inside_out`) fails there with an in-band `Pcurve { Certify { Escalated } }` finding, a row-1 reading, at the split door.

`SplitFinishError::ResultNotAtRest { findings: NotFinished }` already carries the finish's findings typed; `ResultInvalid` is the tier-2 pass before it.

## Fix

Carry the tier-2 findings as `NotFinished` (non-empty by construction), and give `SplitFinishError` a `refusal()` whose `ResultInvalid` and `ResultNotAtRest` arms read `NotFinished::refusal`, as `BooleanError::refusal` does.

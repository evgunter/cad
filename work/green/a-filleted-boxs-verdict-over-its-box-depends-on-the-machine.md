---
id: a-filleted-boxs-verdict-over-its-box-depends-on-the-machine
kind: issue
title: A filleted box's verdict over its box depends on the machine: Ok(Outer) in a cloud container, the pinned refusal on the hosted nightly, at one commit
status: closed
opened: 2026-12-21
closed: 2026-12-24
priority: P2
cost: M
refs: [a-filleted-box-does-not-finish-over-a-box-of-width]
---

Found by BOXFINISH's `boxfinish/plate-past-the-junction` lane (PR 9719), and filed here on
the BOXFINISH orchestrator's ruling: a verdict that depends on the machine is a finding of its own.

**The row.** `editor-core`
`a_faces_loop_reads_each_joint_off_the_body::a_filleted_box_refuses_over_its_box_at_a_blend_faces_volume`
pins a refusal: the filleted box at `Sym<Interval>` over its analyzed box refuses at its finish,
`VolumeUncomputable` at `props_chart_junction_closed`.

**What it reads, by machine, at main `8e57f74293`** (and at PR 9719's heads `ab452380ec` and `5255664810`, where both of its reviewers reproduced the red in their containers):

- In a Claude Code cloud container, the box finishes and its top reads eight stored tangents:
  `Ok([(Outer, [(Tangent, Stored) × 8])])`. The row is red there. It was measured three times:
  - a debug build (opt-level 0), the whole suite at `-j3`;
  - opt-level 1 (`CARGO_PROFILE_TEST_OPT_LEVEL=1`, `line-tables-only` debug info, `CARGO_INCREMENTAL=0`), the whole suite at `-j3`;
  - opt-level 1, the row with one other at `-j2`.
  All three ran with `RUST_MIN_STACK=8388608`, ε 1e-9, on 4 vCPUs of an `Intel(R) Xeon(R) Processor @ 2.30GHz`, with a 13.6 GB memory limit.
- On the hosted nightly the row is not among the failures. That is nightly runs 50585610945
  (`3cee88e99a`) and 50735113468 (`206ab86912`, which holds `8e57f74293`), full suite with the
  slow set at the default ε. They build once at opt-level 2, with `line-tables-only` debug
  info, on `ubuntu-latest` runners. Those logs print failures only, so the pinned refusal is read
  off the row's absence; it was not seen directly.

Nothing changed the test file or its witness between `8e57f74293` and `206ab86912`.

**Not measured:** where the two readings part. Likely candidates are a rounding that differs by
optimisation level, or a scheduling- or hash-order-dependent choice. The first is suggested by
opt-levels 0 and 1 agreeing against 2, but no run here was taken at opt-level 2.

**Why it matters beyond the row.** BOXFINISH's
`a-filleted-box-does-not-finish-over-a-box-of-width` is filed on this witness's refusal, and its
witness reads differently by machine, so that row's status is in question until this one is answered.
(boxfinish/plate-past-the-junction lane)

**2026-12-22 (CIW, from PR 9525's slow set): red on hosted runners too, at
opt-level 1.** Probe run 51193949490 on main at `cbda3686b2` (default ε,
`ubuntu-latest`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) reads the same
`Ok([(Outer, [(Tangent, Stored) × 8])])`, as does PR 9525's slow-set job (run
51171477494), which builds at the same level. So the cloud container is not
what separates the readings. It leaves the optimisation level the likelier
candidate; no hosted run at opt-level 2 was read here.

- 2026-12-23 — **Eight more readings, all of them building** (READREACH,
  `readreach/one-view-of-ends`), in one cloud container: opt-level 1 at
  the default ε, and opt-level 2 at the default ε, 1e-6 and 1e-12, each
  with that branch's change switched off and on. Each reads
  `Ok([(Outer, [(Tangent, Stored) × 8])])`, so that change is not what
  makes it build here. Opt-level 1 was not run at 1e-6 or 1e-12. The
  branch re-cuts the pinned row to this read, as
  `a_filleted_boxs_top_reads_eight_stored_tangents_over_its_box`.
  Not measured: the hosted nightly, so what separated its reading is
  still open.
## Closed (2026-12-24)

The box builds over its box at both optimisation levels, and on the hosted
nightly too, so there is no longer a verdict that depends on the machine.

- **The hosted nightly, opt-level 2**, reads the old row red at the default ε,
  1e-6 and 1e-12 on both 2026-12-23 (`d35fffba5b`, run 51255719130) and
  2026-12-24 (`b5f71c32d3`, run 51517239357). The panic of the 24th is
  `Ok([(Outer, [(Tangent, Stored) × 8])])`, the reading the containers had.
- **In a cloud container, on main `a57470f2951`** with the row changed to ask
  for that reading, the file's ten rows pass in every cell:

| | ε 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| opt-level 0 | builds | builds | builds |
| opt-level 2 | builds | builds | builds |

1.37e-12 is the least ε main admits now (`.config/least-eps`).

The pin of the refusal is gone. The row is now
`a_filleted_boxs_top_reads_eight_stored_tangents_over_its_box`,
beside the ones that read the same top at `f64`, `Interval` and the replay.

**Not found:** which change made opt-level 2 build it, and what made the two
levels differ before.

---
id: two-searches-return-a-band-refusal-ahead-of-a-later-answer
kind: issue
title: Three searches return a band refusal by ? ahead of a later element that could answer, on the line after their call
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found when `scripts/gates/escalation-question-marks.sh` began to read a
`?` that ends a `.map_err(..)` on the line after its call (PR 10061).
These sites stood on main unread by the gate. Each is a search: any
element that holds settles the answer, and an element in band returns
its refusal before a later one is read. Neither is measured.

- `crates/profile/src/validate.rs`, the `CKind::Touch` arm: a touch is
  discounted where it coincides with any shared vertex. A first shared
  vertex in band refuses, though the second may coincide.
- `crates/topo/src/containment.rs`, `carrier_walk`'s boundary pass under
  `Boundary::Verdict`: any edge that holds the point answers
  `OnBoundary`. An edge whose `contact` cannot be read refuses, though a
  later edge may hold the point. The verdict names no edge, so the
  `place_off` ruling (PR 6553) does not cover it.
- `crates/topo/src/ring_path.rs`, the piece on a torus' tube: an end that
  is not definitely off the core circle answers no crossing. The first
  end in band refuses, though the second may decide it.

## What closing it takes

Port each to `geom_core::ladder::climb` with `Answering::Any`, as the
sites on `work/onecopy/question-mark-ladders-the-gate-registered.md`
were, and measure what moves over the `ci` sets.

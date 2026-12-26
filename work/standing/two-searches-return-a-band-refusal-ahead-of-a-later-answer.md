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

- *Gone (PR 11024):* `crates/profile/src/validate.rs`, the `CKind::Touch`
  arm. It climbs the touches, and each touch's corners, under
  `Answering::Any` (`touches_past_corners`).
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

## Read 2026-12-26 (nothing run)

- Both remaining sites still stand: `containment.rs` `carrier_walk` and `ring_path.rs` `paths` (the torus arm's loop over `[off_f, off_t]`), each under a `question-mark: hand-rolled` comment that names this row.
- `carrier_walk`'s boundary pass has a second early return that the `?` gate does not see. An edge read `OffEdge::Unread` on a spiric or spline carrier returns `PointInLoopError::Uncrossable` at once, though a later edge may hold the point and answer `OnBoundary`. Porting only the `?` leaves that one.
- So the port keeps two kinds of rung: the `contact` refusal, and `Uncrossable`, which needs a standing of its own beside a kept band reading.
- The verdict pass runs only from the one call that passes `Boundary::Verdict`; the other call in the file passes `Boundary::Decided`, where the caller has read the edges already.
- The torus arm is a plain "any end not off the core" search with no payload in its answer (`Vec::new()`), so `ladder::climb_any` in `geom-core` fits its shape.

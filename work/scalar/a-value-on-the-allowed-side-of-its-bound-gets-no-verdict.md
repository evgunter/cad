---
id: a-value-on-the-allowed-side-of-its-bound-gets-no-verdict
kind: issue
title: A length or a clearance just inside its bound gets no verdict, where every reading of it says that the claim holds
status: open
opened: 2026-12-23
priority: P1
cost: M
---


A shaft 3 nm under its 10 mm limit, at ε = 1 nm, gets no verdict from
"at most 10 mm". The margin lies between ε and K·ε, so it could be zero
or definitely positive. Either way the claim holds.

- **Lengths:** `crates/editor-core/src/measure.rs` `decide_assertion`
  asks the funnel for a sign and answers `Unevaluated` on every margin
  that it leaves undecided, on either side of the bound.
- **Clearances:** `crates/topo/src/clearance.rs` reads its slivers in the
  same way.
- **Over a box of parameters** it costs more. A limit set to the worst
  case of a stack is met at every point of the box, and its margin runs
  from definitely inside up to zero, which is read as undecided. No split
  helps. `work/clear/an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message.md`
  is that case.

## Done when

`docs/DESIGN.md` `[verdicts.bound]` is true of both, and the reading is
written once, for a length, a clearance and a volume:

1. The reading: a bounding claim's answer from a margin's two ends, one
   sided for `≤` and `≥`. The volume door's half of it is
   `a-volume-relation-is-held-against-epsilon-as-a-mean-thickness`, which
   goes first.
2. `decide_assertion` reads through it. The tests that count refusals of
   `assert_bound` move down, since a leaf of a drive that refused on the
   allowed side no longer refuses for it. No leaf's comparison with the
   witness moves (ERROR-DESIGN E6 leaves an assertion's answer out).
3. The clearance sweep reads through it. Its question of
   self-intersection does not: Zero and definite answer that one
   differently, so it keeps the whole band.

Announce it to CLEAR (the sweep) and ATREST (`measure.rs`) before it is
dispatched.

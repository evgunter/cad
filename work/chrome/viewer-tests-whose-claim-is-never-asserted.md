---
id: viewer-tests-whose-claim-is-never-asserted
kind: issue
title: three viewer tests do not assert the claim they are named for
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection; the tests were not run.

- `p2_place_tool_on_a_whole_split` (`crates/viewer/tests/probe_6356.rs:46`)
  picks a split with the Place tool, prints which door opened and, if a
  `Place` came of it, prints its refusal. It asserts nothing, so a door that
  opens, a door that refuses and a `Place` that refuses all pass.
- `p3_place_tool_on_a_patterned_body` (same file, line 71) computes whether
  the body's door is the family's own Edit and prints the `bool`. It asserts
  nothing.
  The file's header says "the asserts are the claims".
- `solids_over_a_family_is_not_offered_and_then_refused`
  (`crates/viewer/tests/assertion_tool.rs:768`) first asserts that every
  measure in `AssertionMeasure::ALL` is unread over the family, then guards
  its last assertion with `tool.unread(AssertionMeasure::Solids).is_none()`.
  The first assertion makes that guard false, so the commit it describes is
  never performed. The first half does test something.

**A fix.** Run the two probes once, decide whether what they print is right,
and assert it. In the third, delete the unreachable tail and the "or lands"
in its doc, or assert that the commit refuses.

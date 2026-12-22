---
id: north-star-audit-red-on-pose-name
kind: issue
title: The north-star audit scan is red on main since PR 9740's Pose.name
status: closed
opened: 2026-12-22
closed: 2026-12-22
branch: pydoor/north-star-dup-closed
pr: 9763
---


`pncad::all::the_north_star_audit_has_a_row_for_every_tour_stop` fails on main. It is a source scan, run in the hosted job `closure tests (outside the gate)`, and it complains:

> `assembly.rs`: `name: &'static str` in a parameter list with no named owner

This was reproduced on `origin/main` 3ce1042629d:
- The test is red with the message above.
- The same binary, with `demos/tour` checked out from `898e9c032b3^1` (main just before PR 9740's merge), is green.

`git log -S` names 20cf8ac2558 (PR 9740, `pydoor/tour-scenes-document-step`) as the commit that added the `Pose.name` field in `demos/tour/src/assembly.rs` that the scan trips on. Single-commit attribution is not confirmed: with only `assembly.rs` taken from `20cf8ac2558^`, the test is red with a different complaint.

Every PR's merge ref inherits this red; it was seen on PR 9744. The fix is either to name the field's owner where the scan expects it, or to teach the scan the struct-field case.

## Closed

Closed 2026-12-22 by PYDOOR's cross-program sitting as the same red as
`main-red-closure-yml-is-red-after-pr-9748-merged`, which PR 9755 closed.
PR 9740 moved the bench stops' names into a table the scan could not
read; PR 9755 passes each name through `bench_swing`'s literal first
argument in `demos/tour/src/assembly.rs`, and the audit is green on its
closure run.

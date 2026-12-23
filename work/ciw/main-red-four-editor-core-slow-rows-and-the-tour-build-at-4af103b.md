---
id: main-red-four-editor-core-slow-rows-and-the-tour-build-at-4af103b
kind: issue
title: Main red: four editor-core slow-set rows (nightly since 2026-12-16) and demo-tour's build after #9469
status: closed
opened: 2026-12-17
closed: 2026-12-22
---


Filed by CIW, from PR 9525's CI (head `2af1f40`). That PR edits these
test files only mechanically (the node-standing reads), so its slow-set
job selects them. All five reds are on main without it.

**Four slow-set rows, red on main's nightly** (run 49725999592,
2026-12-16, every eps lane), and on probe run 50032980160 on main at
`34b8e0033d` (0 passed, 4 failed). They are red the same way on PR 9525's slow
set:

- `editor-core::all coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls`
  (`crates/editor-core/tests/coincidence_door.rs:3053`, a rung list moved)
- `editor-core::all coincidence_door::two_copies_on_one_axis_glue_their_walls_on_one_axis`
  (`coincidence_door.rs:2956`, a rung list moved; named on
  `a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`)
- `editor-core::all sym_9_retry_interval::sym_9_the_brackets_leaf_needs_no_rung`
  (`crates/editor-core/tests/sym_9_retry_interval.rs:633`: `[1419, 1623, 0, 4]` against the pin `[1399, 1557, 0, 4]`)
- `editor-core::all sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt`
  (also `main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436`)

**demo-tour stops compiling after #9469** (main `4af103ba2d`). `Face::sense`
is now a `FaceSense`, and three sites still read it as a `bool`:
`demos/tour/src/patch_quadrature.rs:171`, `demos/tour/src/teapot.rs:1459`
and `demos/tour/src/uvdump.rs:500`. PR 9535 is the fix.

**Closed 2026-12-22.** The tour's build is fixed by #9535 (`849712e45c`).
The four rows are held on GREEN's slate, which was filed after this one:

- the two `coincidence_door` rows on
  `main-red-two-coaxial-coincidence-door-rows-read-four-vertex-fusions-as-asserted`;
- the two `sym_9_retry_interval` rows on
  `main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436`,
  re-pinned since by PRs 9083 and 9656.

---
id: main-red-two-section-end-poses-close-their-junction-at-1e-12-since-10032
kind: issue
title: main red at 1e-12: two section_end_poses pins expect a junction escalation PR 10032's trig no longer makes
status: closed
priority: P1
cost: E
opened: 2026-12-23
closed: 2026-12-23
---

`section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation`
(`crates/sweep/tests/section_end_poses.rs:568`) fails at ε = 1e-12. It is in the
fast set, so it reds `test (kernel)` on every PR that runs that job.

Its table `JUNCTION_IN_BAND` (`:446`) pins two poses to cut and then escalate
`props_chart_junction_closed`: `(0.7, 3, 3e-4, 0.3)` and `(0.95, 3, 3e-4, 0.5)`.
Both now build and finish with no error.

## Cause

PR 10032 sums `props::trig::series` in Horner form, so `trig_at` reads a small
offset's `cos` a few ulps wide where it was about 19. The escalation came from
that width: the table's doc says the points agree and the decision charges the
enclosure's width as gap. PR 10032's body reports `section_end_poses` run at
1e-9 only.

## Evidence

- Green on main at `2c673e2a6d`, before PR 10032: probe run 51331331309.
- Red on main at `42c927aa72`, after it: probe run 51332068615. The one kernel
  source file that differs between the two is
  `crates/geom-brep/src/props/trig.rs`.
- Red the same way in `test (kernel)` on PR 9530 (run 51326509861) and on the
  branch `ciw/decided-topo` (job 158561948165), both merged with a main that
  has PR 10032.

## Fix

The two poses no longer show the limitation the table names. Check each built
body's volume against its closed form, then either drop the poses from `AXIAL`
and `JUNCTION_IN_BAND` or pin them as built, and re-word the table's doc and
`work/nearpoint/a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude.md`,
which cites these margins.

## Closed (2026-12-23): re-blessed as built, at their volumes

Closed by GREEN's lane A (PR 10238). Both poses' split results hold their closed-form
volumes at 1e-12, to `1e-14` or better (both parts of each). So PR
10032's narrower trig let a correct body through, and the escalation
was only width. `section_end_poses.rs` pins them as
`BUILT_AT_THE_FINE_BAND`, and checks each part's volume against
`axial_volumes`. The nearpoint junction-closure row says why they now
build, and stays open for its class.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.

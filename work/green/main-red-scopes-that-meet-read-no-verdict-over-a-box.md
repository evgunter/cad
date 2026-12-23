---
id: main-red-scopes-that-meet-read-no-verdict-over-a-box
kind: issue
title: scopes_that_meet_are_within_any_upper_bound_over_a_box reads no verdict over the box at opt-level 0, and passes at the CI profile's opt-level 1
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`editor-core::all m10_6_clearance_assertion_interval::scopes_that_meet_are_within_any_upper_bound_over_a_box`
(in the `ci` slow set, so run on a PR that edits its file and nightly)
fails at its first question in a plain local `cargo test` (the dev
profile at opt-level 0): the pin's wall against itself, `≤ 0`, over
`r ±0.05`, through `editor_core::drive::assertion_at`, answers `Ok(None)`
("a clearance's verdict over the box: None"), in 0.05 s. An `Interval`
evaluation of the document over that box ends `Failed { node }` on an
upstream node (ordinal 16), so the assertion is never reached.

- At opt-level 1 (the CI profile's `CARGO_PROFILE_DEV_OPT_LEVEL=1`,
  `CARGO_PROFILE_TEST_OPT_LEVEL=1`) the same test passes locally, in
  4.5 s, on PR 10161's head over main `a609516744d`.
- At opt-level 0 it fails the same way on main `a609516744d` with every
  file under `crates/` main's (PR 10161's four files put back), so it is
  main's and not that PR's.
- Hosted CI: green on the nightly at `d35fffba5b` (run 51255719130,
  4.1 s); red on PR 10161's slow-set job at `c4008a2` (run 51399834097,
  0.02 s, the same message); green again on that PR's slow-set job at
  `8b21ae5` merged over a newer main (run 51426776563, 5.8 s). Which
  merge moved the hosted outcome is not bisected.

An outcome that turns on the optimization level is the defect: the
evaluation's verdict should not depend on how the code was compiled.
The next step is to find which node fails at opt-level 0 and why (a
reading that differs in the last bits between the two builds, or a
budget or stack limit that the slower build meets).

Found by the CLEAR cross-program sitting on PR 10161, which edits the
file (another row of it).

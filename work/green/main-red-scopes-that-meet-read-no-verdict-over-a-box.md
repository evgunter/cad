---
id: main-red-scopes-that-meet-read-no-verdict-over-a-box
kind: issue
title: Main red (slow set): scopes_that_meet_are_within_any_upper_bound_over_a_box reads no verdict over the box
status: open
opened: 2026-12-23
priority: P1
cost: M
---

`editor-core::all m10_6_clearance_assertion_interval::scopes_that_meet_are_within_any_upper_bound_over_a_box`
(in the `ci` slow set, so run on a PR that edits its file and nightly)
fails at its first question: the pin's wall against itself, `≤ 0`, over
`r ±0.05`, through `editor_core::drive::assertion_at`, answers `Ok(None)`
("a clearance's verdict over the box: None"). An `Interval` evaluation of
the document over that box ends `Failed { node }` on an upstream node
(ordinal 16), so the assertion is never reached.

- The nightly passed it at `d35fffba5b` (run 51255719130, 4.1 s).
- It fails on PR 10161's slow-set job (run 51399834097), and it fails the
  same way in a local checkout of main at `c914f6e353` with main's own
  `crates/topo/src/clearance.rs` (PR 10161's only kernel change put back),
  so it is main's and not that PR's. Which merge between the two broke it
  is not bisected.
- Checked again at main `a609516744d` with every file under `crates/`
  exactly main's (PR 10161's four files put back): it fails the same way,
  at the same `expect` ("a clearance's verdict over the box: None").

Found by the CLEAR cross-program sitting on PR 10161, which edits the
file (another row of it).


---
id: two-rows-open-the-revolve-tool-with-no-profile-selected
kind: issue
title: Two whole-app rows are red on main: they open the Revolve tool with no profile selected
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Two rows of `app::properties_pane_tests` (`crates/viewer/src/app.rs`) fail
on main at `3f11449ae`, run alone in a clean checkout:

- `every_tool_opens_from_its_activation_button` presses every tool's
  button with nothing selected. `RevolveAxis` answers `None`.
- `opening_a_tool_writes_nothing_whatever_is_selected` walks nine
  selections and stops at its first, `Selection::None`, for the same
  reason. **So the other eight selections are not being tested.**

The button is right and the rows are behind it: `sweep_buttons`
(`crates/viewer/src/pane/create.rs`) greys "Revolve…" until a profile
with a loop is selected (`sweep_admission`), and "Revolve opens a pick of
the line it turns about" (`08f81ce8d`) made that button a tool's door, so
these rows began to press it. No CI job on main runs these rows on a
merge, which is why main looks green.

The fix is in the rows: open `RevolveAxis` with a profile selected, and
expect it closed with any other selection. Found on
`doors/author-a-sweep`, which leaves the rows as they are.

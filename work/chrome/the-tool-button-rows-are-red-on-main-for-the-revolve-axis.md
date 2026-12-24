---
id: the-tool-button-rows-are-red-on-main-for-the-revolve-axis
kind: issue
title: Two rows on main are red: the Revolve axis tool does not open from its button in them
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Run on main `cc38bd4ea` with `--features app`, by the unit `doors/lists-keep-their-entries`:

- `app::properties_pane_tests::every_tool_opens_from_its_activation_button`: every tool opens but `RevolveAxis`, which answers `None`.
- `app::properties_pane_tests::opening_a_tool_writes_nothing_whatever_is_selected`: "the premise, with None", the same tool.

Not traced: whether the button is gone or greyed, or the rows' fixture no longer offers it.

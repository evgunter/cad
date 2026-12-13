---
id: a-repick-form-opens-at-the-panes-top
kind: issue
title: a row's repick button opens its form at the Properties pane's top, so every row moves under the pointer that clicked
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

From the delta review of PR 9033 (`ux/editing`). A reads row's
`Re-pick tool…` button (`relation_rows`, `pane/properties.rs`, drawn
under the selection's rows) opens the repick form through
`Tools::open_repick`, and the form is drawn by `repick_tool_ui` at the
top of the Properties pane, above the room `pane::hold` reserves
(`ViewerBehavior::properties_ui`). The form arriving pushes every row
down, including the row whose button the pointer just clicked.

`pane::hold` does not hold the tool forms: they change under the hand
working them, or with a pick in the viewport. Holding this one by
scrolling would scroll the form that just opened out of view, above the
pane's top, which is where the person has to look next (PR 9033 tried
it; `a_committed_trace_is_let_go_and_the_reopened_form_traces_nothing`
went red).

## The design question

Where a form opened from a row belongs. The options are: at the pane's
top as now, with the rows moving; beside or under the row that opened
it, so nothing above the pointer moves; or a window or popover of its
own. Each changes where every other tool form is read, so it is a
question for the program's design, not this row's implementer.

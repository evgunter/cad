---
id: a-held-mate-with-no-way-out-says-its-refusal-twice
kind: issue
title: a mate held between two spaces with no press to offer says nearly the same refusal three times
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/said-at-the-button
closed: 2026-12-23
pr: 9989
---

## Finding

From the review of PR 9819's delta. Where a mate is held between two
spaces and neither act that would relate them is a press, the placement
panel says, one under another

- the row's own line: which space the `to` is in and which the placement
  is into (`off_target_row`, `crates/viewer/src/pane/create.rs`);
- what refused moving the placement, and what refused placing the body
  here, each in its whole sentence with its advice
  (`session::Stopped`);
- the pending line under the rows: why the draft as it stands is held
  (`tool_pending`, `place_tool_ui`), which is the first line again as a
  refusal.

The advice a refusal carries can also name the way the next line says was
refused: a mate refused for its space says to change the target, over the
line that says why the target cannot change.

## Wanted

Each thing once. The pending line goes where the rows already say why the
draft is held, and advice for a way just tried and refused is left out.
The refusals are typed values with one sentence each
(`Refusal::said`), and the advice is part of that sentence, so leaving it
out is a change to what a refusal says and not to this panel alone.

## Closed (2026-12-23)

PR 9989. The row says why the draft is held, once, and what stopped the ways
out is said once under the last row that reads that space. The advice is left
out by asking the edit's refusal for its problem alone.

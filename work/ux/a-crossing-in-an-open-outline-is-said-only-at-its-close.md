---
id: a-crossing-in-an-open-outline-is-said-only-at-its-close
kind: issue
title: an open outline whose sides already cross says so only once it closes
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

An outline that has not closed is *unfinished* while its steps follow one
another and each can be drawn (`profile::path::prefix::Short`). Two faults
that no later step can mend are therefore said late:

- **Its sides already cross**, each other or a closed loop beside it.
  `validate` asks it of whole loops, so it is said once the outline
  closes (`crates/editor-core/tests/review_outline_held_2.rs`,
  `an_open_chain_that_crosses_itself_is_refused_at_its_close`).
- **A fillet, or an arc onto a point, waits for a side that cannot be**:
  a fillet between two headings along one line, or an arc onto the point
  it starts at. It is said once that side is written.

## Wanted

Each said at the step that makes it. A crossing check of half an outline
is a second geometry judgement, with exceptions for the first side and the
last, so it is worth having only if people are caught out.

## Why P3

The crossing is on the picture as it is drawn, nothing builds from the
outline, and the refusal comes at the close with its place.

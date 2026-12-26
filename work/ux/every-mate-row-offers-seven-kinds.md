---
id: every-mate-row-offers-seven-kinds
kind: issue
title: Every row of the placement editor offers seven kinds of mate, before and after it is picked
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## What

Every row of the placement editor draws the seven kinds of mate as buttons
(`MATE_KINDS`, `mate_row_ui` in `crates/viewer/src/pane/create.rs`), and a
mate of three pairs draws them three times. Most of the seven cannot read
what the row was given, and a press on one of those leaves the draft held.
The words that matter (what is picked, the sense, the offset) stand under
them.

## Done when

- A row shows the kind it is, and offers another kind where a person asks for
  one, those that read what it holds first.

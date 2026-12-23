---
id: the-viewer-has-no-layout-for-a-phone
kind: issue
title: The viewer has no layout for a phone: its panes do not fit a narrow screen
status: open
opened: 2026-12-23
priority: P3
cost: H
refs: [the-checks-window-clips-its-findings-in-a-narrow-window]
---

## What

Disclosed at `crates/viewer/README.md:256`.
`the-checks-window-clips-its-findings-in-a-narrow-window` is one case of
it.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

At 390 pixels wide the model and one pane at a time can be used.

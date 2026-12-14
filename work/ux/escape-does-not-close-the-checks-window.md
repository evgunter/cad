---
id: escape-does-not-close-the-checks-window
kind: issue
title: Escape does not close the Checks window
status: closed
opened: 2026-12-10
priority: P3
cost: E
branch: ux/chrome-tail
closed: 2026-12-14
pr: 9146
---

## Finding

`click "checks: 1 note"` (the checks badge) opens the Checks window over the
viewport; `key Escape` leaves it open (the next dump still has
`Checks` and its finding). Escape closes the floating windows.

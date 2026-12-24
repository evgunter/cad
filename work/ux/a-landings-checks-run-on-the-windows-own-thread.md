---
id: a-landings-checks-run-on-the-windows-own-thread
kind: issue
title: The window freezes while a finished result is checked: once for a slow body, and after every edit where two bodies overlap
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
pr: 10425
branch: ux/checks-off-the-window
---

## What a person sees

Measured on `ux/unrelated-edits` (release build, 4 cores, single runs, so to about a factor of
two), which keeps a landing from asking again what has not changed:

| Document | When | The window is frozen for |
|---|---|---|
| a bar cut by two crossed bores | once, when the cut lands | 0.7 to 0.9 s |
| a plate with holes, and a block that runs into it | after every edit, whatever it changed | 0.1 s |
| a union of 12 blocks, each touching the next | after every edit | 0.02 to 0.03 s |

Before that branch the overlapping case was seen at 0.16 s to 1 s.

## Where it is

`DocSession::land` (`crates/viewer/src/session.rs`) gathers the product and runs
`run_checks_at_rest_on` on the window's own thread. `crates/viewer/GUI-DESIGN.md` asks that slow
work leave it.

- **The first landing** of a body pays for its shells' roles (`topo::classify_shells`) and the
  gather's census, once.
- **An overlap** is intersected again at each landing, to say where the two bodies meet
  (`checks/at_rest.rs`, `localize`), though neither has changed.
- **The coincidence rows** are judged against the document's assertions each time
  (`checks.rs`, `door_rows`): 19 ms for the union's.

## What would help

An overlap's answer could be kept by the two copies it was asked of, each by content. That does
not help the first landing. Running the checks on a worker would help all three, and the badge
would then read pending until they settle, as the coincidence door's does. The kernel's own check
is the `atrest` program's ground; nothing here says that it is slow for what it does.

## Closed (2026-12-24)

PR 10425: a worker of its own gathers the product and checks it, and the picture is drawn when it is worked out. A drag draws on every frame, also where the document is quick: each index is drawn, one run behind the pointer at most as long as an index takes. What is drawn, and the words that go with it, is one value (`app::drawn::Drawn`).

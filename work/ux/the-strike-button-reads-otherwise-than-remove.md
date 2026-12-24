---
id: the-strike-button-reads-otherwise-than-remove
kind: issue
title: the placement editor's one button for the rows a target change strands says strike, and each row says remove
status: closed
opened: 2026-12-22
branch: ux/easy-said
priority: P3
cost: E
closed: 2026-12-24
pr: 10235
---


## Finding

After a target change, the placement editor offers "strike the 2 that
read <space>" (`crates/viewer/src/pane/create.rs:1474`), and the refusal beside it says
"re-pick or strike the marked rows" (`crates/viewer/src/session/refuse.rs:1532`).
A mate row's own button says `remove`, as the Properties pane's does,
and the rows this button takes then read `removed`: one act under two
words. The button also takes values typed over the old space, whose
rows have no `remove`.

Found by the sweep for `a-mate-is-removed-by-ticking-struck-out`.

## Fix

Say "remove" in both, with the refusal's sentence naming the button the
person sees.

## Closed (2026-12-24)

PR 10235. The button says remove, and the refusal that asks for it says the same words.

---
id: the-far-side-of-a-flip-is-refused-and-not-enumerated
kind: issue
title: A leaf whose decision flips is refused: the branches on the far side are not enumerated
status: open
opened: 2026-12-23
priority: P3
cost: X
points: 20
---

## What

Disclosed at `docs/ERROR-DESIGN.md:176`. `FlipCrossing` names the
decision, and its mass goes unanswered. A study that expects a change of
topology under tolerance would want each side answered.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Each side of a flip is evaluated and reported with its own mass, or the
page says that a flip is always the finding.

---
id: the-green-outline-on-a-mated-copy-is-explained-nowhere
kind: issue
title: The green outline drawn while a placement is edited is explained nowhere
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## What

While a placement is edited, green lines are drawn in the picture beside the
two colours of the picked pairs: the outlines that the bodies were extruded
from (the theme's `profile` colour), each where it was sketched. So once the
copy is mated away, its outline stays behind on the floor. No line of the
panel, hover or legend says what they are. A reviewer of PR 11297 who used the
editor as a stranger could not tell whether they marked the copy, a preview or
a problem.

## Done when

- The outlines are not drawn while a placement is edited, or are drawn where
  the copy stands, or something says what they are.

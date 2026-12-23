---
id: a-gap-or-distance-is-offered-on-faces-that-are-not-parallel
kind: issue
title: a gap or a distance between two faces that are not parallel is offered, commits, and then fails
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/measure-faces
pr: 10145
closed: 2026-12-23
---

## Finding

Found by the review of PR 10088. With two faces picked that are not
parallel, the assertion tool offers `gap` and `distance` and commits
either. The measure then fails, in the kernel's words, and the
requirement has no answer because what it reads failed. It was so before
that PR.

`AssertionTool::unread` (`crates/viewer/src/combine.rs`) greys a measure
by the kind of what is picked (a face, a body, a family), and the tool
holds each face by name and reads no plane.

## What is owed

The two measures greyed over such a pair, with the reason first on the
hover, as they are over a body. The faces' planes can be read off the
landed evaluation, as the split tool reads its plane.

## Closed (2026-12-23)

PR 10145. The assertion tool asks the kernel what the measure would answer (`entity_measure`), and greys a gap or a distance that would refuse, with the reason on hover.

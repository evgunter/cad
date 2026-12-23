---
id: a-tool-outside-the-combine-menu-offers-a-commit-the-door-refuses
kind: issue
title: the blend, shell, loft, assertion and profile-on-a-face tools offer a commit that the door refuses, and say why only after the click
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by the `ux/combine-offers` lane, sweeping for siblings of
`the-boolean-tool-offers-a-commit-the-door-refuses`. The tools of the
Combine menu ask the door before they offer a commit
(`ViewerBehavior::judged_commit_row`, `crates/viewer/src/pane/create.rs`).
Five others still draw theirs through `tool_commit_row` with the op their
picks form, unasked: the blend tool, the shell tool, the loft tool, the
assertion tool and the profile-on-a-face tool.

What the door answers, asked with `DocSession::creation_refusal` of the
ops those tools form (the panels themselves were not driven):

| op | the door |
|---|---|
| a shell of a pattern | "reads an unnamed variable, which is a list of bodies, where it takes a body" |
| a shell of a split, both halves unsaid | "Split is not a body in this document" |
| a distance between faces of two bodies in two spaces | "Measure would read the space of Extrude and the space of Extrude, and only a placement relates two spaces" |
| a distance with a face of a pattern's member | "which is a list of bodies, where it takes a body" |

So a person picks two faces, presses the commit and is refused, where
GUI-DESIGN G6 says that nothing is offered that does nothing.

## Fix

Ask `creation_refusal` of each, as `judged_commit_row` does. The loft and
the profile on a face form their op at the click, from a measurement, so
theirs want the split that the pattern tool has (`pattern_refusal`): the
door asked with a stand-in for what is measured.

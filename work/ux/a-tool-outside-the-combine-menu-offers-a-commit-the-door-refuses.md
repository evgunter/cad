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
(`ViewerBehavior::judged`, `crates/viewer/src/pane/create.rs`).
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
`crates/viewer/README.md` says: "Other controls stay when they cannot be
used, disabled, and say why."

## Fix

Ask `creation_refusal` of each, through `judged`. The loft and the
profile on a face form their op at the click, from a measurement: form it
as the panel draws, the measurement kept per landed run, as the pattern
tool does (`pattern_op`, `DocSession::step_clear_of`).

## Read 2026-12-26 (nothing run)

Are all five still unasked? Four are. The loft tool's new loft now goes through `judged`
(`crates/viewer/src/pane/loft.rs`); only its commit of a match on a standing loft is `formed`.
`blend_tool_ui`'s commit, `shell_tool_ui`, the assertion panel and `profile_on_face_ui`
(`crates/viewer/src/pane/create.rs`) still pass `formed(..)` to `tool_commit_row`.
Does the profile on a face form its op at the click? Not now: `Drafts::on_face_op`
(`crates/viewer/src/drafts.rs`) is called as the panel draws, from the trace already shown. The
other three also hold their op as they draw, so each has an op to hand to `judged`.
Cost of asking each frame: `DocSession::creation_refusal` keeps its answer per document and op,
but `reads_the_run` says true for every op outside the Combine menu, so for these it is asked
again at each landing.

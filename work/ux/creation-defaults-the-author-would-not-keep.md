---
id: creation-defaults-the-author-would-not-keep
kind: issue
title: the revolve's default axis stands a profile-width clear, so a first revolve makes a ring
status: closed
closed: 2026-12-11
opened: 2026-12-10
priority: P1
cost: M
---

## The rule (Ev, in chat, 2026-12-10)

"These defaults should go away, and in general things shouldn't have
defaults unless users are likely to actually want to keep them."

## Ev's ruling (in chat, 2026-12-10)

Some defaults are necessary, because there is deliberately one path
for making a thing and editing it (no parallel create forms), and undo
has to work while a thing is first made, e.g. undoing one added
segment of a path. So a creation inserts a node and the author edits
it. But a default must be **sensible and minimal**: not a whole extra
part to delete (`the-viewer-opens-on-a-sample-part`), not four path
segments where one would do, not a segment that starts at nonzero x
and y, and never one that is not valid where it is put.

## What is left

PR 8959 applied the ruling to the path loop (a blank row), a new path
step (placed where it stands), the rectangle and circle loops, the
extrude depth and the blend size. What remains is the **revolve's
default axis**, which is placed one profile-width clear of the profile,
rounded outward (`pane::create`'s `revolve_axis_x`, read off
`profile_extent`), so the default result is a ring (`origin x =
-0.12 m` for an 80 × 50 mm rectangle); an author revolving a
half-section wants the axis on the profile's edge. Where it goes is a
design fork, `[ev]` PR 8952; this row waits on it.

The other fixed creation sizes a sweep found (shell, tubes, loft,
traced profile) are `creation-defaults-the-first-sweep-left-fixed`.

## Closed

The fixed-number defaults landed in PR 8959. The residue, the revolve's
default axis, was ruled on PR 8952 (Ev, 2026-12-11): there is no default
axis, and Revolve opens the axis pick. That is built with the axis pick
under `the-revolve-axis-is-not-drawn`, so this row closes.

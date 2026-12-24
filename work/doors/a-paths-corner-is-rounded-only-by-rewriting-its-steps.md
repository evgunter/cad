---
id: a-paths-corner-is-rounded-only-by-rewriting-its-steps
kind: issue
title: viewer: a drawn corner is rounded only by rewriting the steps on both sides of it
status: open
opened: 2026-12-24
priority: P2
cost: H
design: true
refs: [adding-a-path-step-breaks-the-profile, the-viewer-has-no-sketcher]
---


Found by driving the sweep tool as somebody new to it
(`doors/author-a-sweep`, 2026-12-24).

**What happens.** `Add step` three times on a new path draws three legs
with two sharp corners, since `sketch::placed_step` turns a corner at the
open end, which suits a polygon. A profile centred on its origin reaches
across every corner's axis, so the first sweep most people commit is
refused: "round the corner with fillet(r), r greater than the section's
reach inside the bend". The advice is right, and there is no control that
does it. `line to` ends on the corner itself, and a fillet is written
between two sides that are bound and not ended. So by hand the row before
the corner becomes `head at angle`, a `fillet corner` goes in after it,
and the row after it becomes a heading and `end fillet side at`. What a
person can do in one go is draw the bend from the start: `continue
smoothly`, then `tangent arc to`.

**What would help**, in the order of what each is worth:

1. A door on the corner, in the step's menu and as the refusal's offer
   (`crate::recourse`, beside `DeclareCusp`, whose act edits the same
   program): *round this corner*, with a radius to type. It serves a
   profile as much as a path. What it writes is the design question. The
   steps above lose the corner's own point, which the person wrote and an
   expression may drive.
2. For a path, `Add step` going on from a leg smoothly rather than
   turning a corner.

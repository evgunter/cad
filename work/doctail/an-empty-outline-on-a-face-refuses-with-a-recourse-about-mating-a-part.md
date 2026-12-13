---
id: an-empty-outline-on-a-face-refuses-with-a-recourse-about-mating-a-part
kind: issue
title: A profile drawn on a face with no loops refuses face_chart_unleverable, with a recourse to mate a part, where a profile with no loops elsewhere evaluates as the empty region
status: closed
opened: 2026-11-22
priority: P3
cost: E
closed: 2026-12-13
pr: 8981
---

Found by VSEAM's review of PR 7465 (2026-11-22). Filed by the VSEAM orchestrator. The old fused binding behaved the same way.

`Doc.draw_on_face(body, face, [])` is accepted at the door and refuses at `evaluate` as `face_chart_unleverable`: the chart "has no faces… Recourse: mate a part that has a body". `Node.profile([])` evaluates, as the empty region.

The viewer README says "a profile with no loops is the empty region: it evaluates and draws nothing", and the viewer's New profile on a face inserts exactly such a profile. Check whether the GUI's empty on-face profile meets this refusal too.

Two things are wrong:
- the recourse sentence does not describe the cause;
- the chart's leverability depends on the loops, which a chart should not.

## Evidence: the GUI's empty on-face profile meets it (CHROME, 2026-12-04)

Yes. In PR 8180's first draft of the held-face row, the startup plate's top cap was held by the profile-on-a-face form, and `NEW_PROFILE_ON_FACE` was clicked twice. The form commits `SessionOp::DrawOnFace` with no chains when no face is traced (`Drafts::on_face_op`, `crates/viewer/src/drafts.rs`). After landing, the drawn profile's tree row read `Failed`: "Profile 2 failed: the face's chart's turn cannot be levered over what it carries: the body this node, carried through a frame's turn, has no faces, so it has no extent to lever a verdict over. Recourse: mate a part that has a body" (hosted run 47287443846, job 144888154048, `app.rs:8940`). So every New profile on a face the GUI makes shows as failed until a loop is drawn into it. The row now draws a square instead.

## Closed (2026-12-13): by PR 8981 (UX)

UX's PR 8981 (`ux/viewport`) removes this refusal. It no longer
refuses an empty profile for want of extent (`eval::anchor::loops_reach`
no longer answers `NoExtent` for no loops), so an empty profile on a
face or on a datum's frame evaluates as the empty region, as one with
no loops elsewhere does. The seam is pinned by
`datum_authoring::an_empty_profile_on_a_datums_frame_evaluates` (on a
datum mated to a block's top and offset 5 mm) and by the three
face probes. Each goes red with the refusal put back. Closed by the UX
orchestrator, since the change rode UX's PR. DOCTAIL's log has a note.

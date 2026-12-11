---
id: adding-a-path-step-breaks-the-profile
kind: issue
title: inserting a path step with + fails the whole profile and the refusal points at a Python method
status: dispatched
opened: 2026-12-10
priority: P1
cost: M
branch: ux/minimal-defaults
---

## Finding

On a closed 10 mm square path loop (`Add path loop`), pressing `+`
on row 3 (`crates/viewer/src/pane/profile.rs:974`) inserts a step
(`new_row_step`, `profile.rs:1063`) and the profile at once reads
FAILED:

> "Profile 1" failed: profile loop 0 refused at step 5: this junction
> reverses onto the incoming direction at any precision you could care
> about (turn margin 0 m on a 0.01 m arm): an undeclared cusp.
> Recourse: if intended, author .cusp() at an interior junction;
> otherwise move the geometry. At the seam the closing leg arrives
> REVERSED: rotate the loop's authoring origin, or cut the seam at a
> corner

So a single click on "add a segment" takes a valid profile to a
failed one, and the drawn loop loses a side (`s17.png` in the run:
one edge missing, no mark at the failing junction).

Three separate defects:

1. The inserted step is degenerate in place: it doubles back on its
   neighbours. An inserted step should leave the loop valid, e.g. by
   splitting the segment it is inserted into at its midpoint, or
   (per `creation-defaults-the-author-would-not-keep`) be a blank row
   that does not evaluate until it is filled in.
2. The recourse says "author .cusp()", the Python door's spelling
   (`crates/profile/src/path.rs:2345`); in the viewer the recourse is
   the `cusp` verb in the row's menu.
3. "step 5" does not match the row numbers the editor shows (0–4).
   Either the editor's numbering or the refusal's has to change so
   they agree.

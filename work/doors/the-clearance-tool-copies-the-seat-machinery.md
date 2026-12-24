---
id: the-clearance-tool-copies-the-seat-machinery
kind: issue
title: The assertion tool re-implements Seats' pick rule and survival and the mirror tool's face survival, and so has no split-half chooser
status: open
opened: 2026-11-02
priority: P3
cost: M
---

Found by the style review of PR 6357 (finding 13).

`viewer::combine::AssertionTool` (the clearance tool when this was filed) holds its two seats outside `Seats`
but declares their roles in its vocabulary (`Seat::AssertedFirst/Second`,
`FaceRole::AssertedFirst/Second`), and re-implements:

- the pick rule (`next`, "the seats' pick rule");
- the body survival step (`reconcile`, cf. `Seats::reconcile`) and
  respeak;
- the mirror tool's face survival (`reconcile_faces`, a two-slot
  `MirrorTool::reconcile_plane`) and its event (`AssertionEvent::FaceLost`
  is `MirrorEvent::PlaneLost` plus a role, `Say` and `Display` copied).

Why the body seat is not a `Seats` is argued on `AssertedPick` (a
construction copied several times names no one copy, so the tool
refuses the pick; `Seats` would seat the construction). That reason
holds for the body seat's pick, not for its survival or the face seat's.

## Repair shape

A seat value that can hold a body or a face, with one pick rule and one
survival step, shared by the clearance and mirror tools; `Seats` keeps
its copy-to-body rule as a policy the clearance tool opts out of.

## Merged from `the-clearance-tools-seats-are-narrower-than-the-other-tools` (2026-12-24)

Because the tool holds its seats outside `Seats`, a body seat holding a split picked in the graph offers no choice of half, where every `Seats`-held seat does. `AssertionTool::seat_body` stores the bare node, and a split names no one body. The half can still be picked as a face in the picture.

Done when the shared seat gives the assertion tool the same half chooser. That row's second point, a seat whose body is not drawn, is `a-clearance-seat-on-an-undrawn-body-certifies-and-draws-a-leg-to-nothing`.

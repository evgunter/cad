---
id: the-face-support-reader-is-unexercised-on-seamed-holed-and-certified-faces
kind: issue
title: cover::face_support_along is unexercised on a full-turn seamed face, a face with an inner loop, at Interval and at a dual
status: open
opened: 2026-12-06
priority: P2
refs: [8186]
---


Found by the review of PR 8186's axial pass.

`crates/topo/src/cover.rs` `face_support_along` claims an upper bound
on `x·e` over any face with an outline. Its rows
(`cover::face_support_rows`, `offset_axial::support_rows`) and the
review's probes cover the following:
- torus patches and their complements, sphere zones and an unseamed
  sphere cap;
- a cone cap holding its apex;
- the elbows' spiric-rimmed torus faces;
- lone-vertex faces;
- all of it at `f64` only.

No row or probe exercises these cases:

- a full-turn face carrying a seam edge (a torus or a sphere band as
  the revolve mints it), whose seam is read twice by `boundary_cover`;
- a face with an inner loop;
- `T = Interval`, where `ArcWindow::extent` takes the hull of crest and
  end when the in-span reading is undecided, and the crest's placement
  runs at the certified scalar;
- a dual, whose value channel should be the base build's.

## What would close it

A row per case, each against a closed-form or sampled extreme, with a
control that can fail.

## Note (2026-12-23)

`sweep session_box_reach` now reads the support on seamed full-turn faces
(the lemon and the barrel, both ways about their seam), against closed
forms. A face with an inner loop, `Interval` and a dual are still not
exercised by a row of their own.

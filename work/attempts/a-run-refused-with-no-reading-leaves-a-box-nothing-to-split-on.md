---
id: a-run-refused-with-no-reading-leaves-a-box-nothing-to-split-on
kind: issue
title: A run of a face refused with no reading leaves a box nothing to split on where a wall may come back
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`census::wall_comes_back` leaves one reading open where some member of a box may find
the wall through. The runs of a face tell it what they were refused for
(`line_runs::FaceUnread::may_be_inside`, `crates/topo/src/line_runs.rs`), and some
refusals carry no reading: a curved trim with no verdict (`Trim`), a schedule of rays
that ran out, in the plane and over a region (`RayExhausted`,
`RegionRayExhausted`), a loop on a curved face that did not read, and a boundary
meeting left unread (`MeetKind::Unread`). A ray that grazes over a box may settle at a
member, so they are not one answer for every member. The search then says clear, with
nothing on the record.

By reading, in both reviews of PR 11310. None came up in the 956 boxes drawn there.

Done when such a refusal hands on what it went without, or a draw at a schedule that
runs out shows that no member of the box is through.

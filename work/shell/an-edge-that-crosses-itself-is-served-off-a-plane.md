---
id: an-edge-that-crosses-itself-is-served-off-a-plane
kind: issue
title: A moved edge that crosses itself is served where no plane carries the face it bounds
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset]
---

An edge that an offset door moved is read against itself on a face whose
carrier is `Surface::Plane` alone (`crates/topo/src/edges_apart.rs`,
`pairs_stand_apart`, by `face_normal::face_plane`), as tier 3 reads a face's
boundary (`crates/topo/src/validate.rs`, check 9, by
`crates/topo/src/loop_crossing.rs`). On any other face, a geometrically flat
one on a spline surface among them, one that crosses itself is served.

**The body** (from the review of PR 11692, at ε = 1e-3, in units of 300 ε).
The bulb prism of
`crates/step-import/tests/a_moved_spline_edge_that_crosses_itself_refuses.rs`,
whose half neck is 0.197, with both its flat ends restated on
a bilinear B-spline net of the same plane, and their three edges as sections
of the nets. Tier 3 passes it. Moved in by 0.2 and by 0.22:

- `offset_surfaces_together` answers `Ok`, with two edges across themselves,
  and tier 3 passes what it made;
- `shell` answers `Ok`, a finished body with two edges across themselves.

With one end alone on a net, the end on the plane refuses it. An edge between
two curved walls is not read either, and no body was built that shows one
crossed.

**Why it is P2 and not P1**, though the design page marks the gap (O4 in
`crates/geom-brep/README.md`). No door is known to make such an end: a flat
end written to STEP on a net and read back is a plane again
(`crates/step-import/src/recognize.rs`), and every door then refuses it. The
body above was made by a test's own door.

**What would close it.** For a flat face, a normal read off its net where all
of it lies within the band of one plane. The importer's reader of that is at
`f64` and is its own (`recognize::try_plane`), so it would have to move to
where topo and the importer both reach it. The reader of an edge against
itself takes that normal as it is. Tier 3's check 9 should take the same one,
so that the door and the gate stay one reading. A face that is truly curved
has no one normal, and an edge of it wants the reading on the face's chart, or
in space as pairs of edges of a curved face are read now
(`census::meet_off_joints` with no plane).

**Since PR 11603** tier 3 reads an edge against itself on every face, off a
plane too, by the pair reading in space (`crates/topo/src/loop_crossing.rs`,
`edge_meets_itself` with no plane). So a finished body no longer holds one, and
what is left here is the door: `pairs_stand_apart` asks the same reader on a
plane's faces alone, and an offset that does not finish its body still answers
`Ok`. The reader takes any face now.

The body above, both ends on nets, was run again at ε = 1e-3 (main
`ea04d42367a` against PR 11603). The body as it stands passes tier 3 on both.

| moved in by | main: finish, and shell | PR 11603: finish, and shell |
|---|---|---|
| 0.1 | Ok, Ok | Ok, Ok |
| 0.2, 0.22 | Ok, Ok | `LoopSelfMeetingUndecided` |
| 0.24 | Ok, Ok | `LoopCrossesItself` on both flat ends |

The offset answers `Ok` in every one, on both. At 0.27 and more the wall's own
offset refuses first. At 0.22 the reading on a plane already decides the same
edge crossed, and the reading in space leaves it undecided.

---
id: a-loops-side-at-a-meeting-of-no-decided-angle-is-read-at-the-boxs-place
kind: issue
title: A loop's own crossing is read at the box's place for a meeting of no decided angle, and not shown for a member's
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**`loop_crossing::Reader::meeting`** (`crates/topo/src/loop_crossing.rs`) reads whether a loop crosses
itself where two of its edges meet, from the half-disc beside each at the meeting's parameter
(`Sector::inside_edge`, `crates/topo/src/validate.rs`). Over a box that parameter is one the search
reached, and a member's own meeting can stand elsewhere in the stretch where the two are within the
zero (`curve_pair::Meeting::point`).

**For a crossing with a decided angle the two agree.** Its window proves that the sine between the
curves keeps its sign over a region that holds the whole stretch (`Polish::closest`,
`walk::crosses`), so the half-discs stand to each other alike all along it.

**For one with none it is not shown** (`MeetingKind::Undecided`: a touch that the walk found, or two
crossings that are one meeting). There the sine can be definite at one place of the stretch and in
band, or of the other sign, at another. A box could read a touch where a member reads a crossing,
or the reverse. Read, not driven. A crossing refuses the body, so the case to look for is a box that
reads a touch.

**First step:** one loop with two arcs that touch by the walk, over a box that slides the found place
along the touch's arc, against its members.

**Closes when** such a meeting is asked over its whole stretch, or is shown to answer alike all along it.

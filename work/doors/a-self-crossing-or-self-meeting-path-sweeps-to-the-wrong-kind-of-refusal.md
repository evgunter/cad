---
id: a-self-crossing-or-self-meeting-path-sweeps-to-the-wrong-kind-of-refusal
kind: issue
title: A sweep along a path that crosses or meets itself is refused as a kernel defect, or as six unrecorded contacts
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the review of PR 10516 (its probes: `crates/viewer/tests/review_10516.rs`
on `doors/author-a-sweep-review`), and run again on `doors/author-a-sweep`.
The path is good in both; the sweep of a 4 mm square section along it is
what is refused (`crates/sweep/src/path_sweep.rs`).

- **A path that crosses itself**: "the swept body is not a finished body:
  a face's loops do not bound one region (2): a face's boundary crosses
  itself [...] There is no way through: this is a kernel defect or a
  damaged file; report it". It is neither. It is what the author drew.
- **A smooth path typed back onto its own start** (a racetrack, ending at
  the start's coordinates and not at `Start`): "a contact disagrees with
  its records (6)", then six sentences of the shape "two vertices at one
  position at (-0.0019999999999999983, -0.002, -4.163799117101001e-18) is
  an unrecorded contact. Recourse: move the geometry so the faces clearly
  touch or clearly part".

Both are the finished-body check answering for the sweep, after the build.
The sweep should say them itself, as facts about the path: which legs the
section meets itself between, and the way through (move them apart by
more than the section's reach, or, for the second, that a path has two
ends and the body's ends would meet).

No program's `paths` claims `path_sweep.rs`, so it is filed with the door
that brought it to a person.

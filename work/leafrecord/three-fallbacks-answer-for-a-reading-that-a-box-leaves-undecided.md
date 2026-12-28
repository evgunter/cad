---
id: three-fallbacks-answer-for-a-reading-that-a-box-leaves-undecided
kind: issue
title: Three choices of a carrier or a pose fall back without a reading where a box leaves the one before undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by reading (2026-12-27), on main at d1e9289c4ce, beside
[an offset's corner](an-offset-corner-drops-an-undecided-sense-of-its-crossing.md),
whose class they share: an answer that needs no reading stands behind a reading
that a box leaves undecided, and the undecided one goes off the record. **None
has been run.**

- `crates/topo/src/boolean/join.rs::held_off_the_value`: whether a plane × cone
  pair reads as the two lines through the apex at the face's own reach.
  Undecided answers "no", its escalation superseded, and the pair rides its
  open conic, where a member takes the straight lines. The lint's reason says
  that the arc's "own readings decide"; none was found that asks this again. Its
  verdicts stay on the record, so the nominal has to be in the band's gap too.
- `crates/geom/src/surfaces/elliptic.rs::reads_round`: `Form::Round` is asked,
  then `Form::Elliptic` answers without a reading. A member whose two half axes
  agree within the zero stores a cylinder and the box an elliptic one. The one
  production caller is `step-import`'s `swept_wall`, at `f64`, so no box gets
  there today. **The next caller does.**
- `crates/geom-brep/src/curve_pair/pose.rs::line_line`, arm `Beside::Ends`:
  where neither "one line" nor the tilt is shown it answers `Generic` with no
  meeting, and drops both. `first_road` says that its caller owes a longer
  reading after it. Harm unlikely, since the ends found the meeting.

**Done when** each is either left open over such a box, or carries beside its
drop the reason why every member goes the same way.

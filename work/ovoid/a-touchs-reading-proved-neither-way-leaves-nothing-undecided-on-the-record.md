---
id: a-touchs-reading-proved-neither-way-leaves-nothing-undecided-on-the-record
kind: issue
title: A touch's reading that is proved neither way leaves nothing undecided on the record, so its refusal reads as final
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found while merging main into PR 10499, by reading; no leaf was measured to
be refused for it.

`geom_core::k_stats::proved` answers whether a margin is proved positive. A
question of two ways asks it once each way. The sign shown goes on the
record. Where an enclosure straddles zero neither way is proved, and `proved`
drops the escalation, so the refusal that follows leaves nothing to say that
a narrower box may settle it. Its three callers:

- **`faces_as`**, which `touch_shares` and `ray_pair` ask
  (`crates/topo/src/census.rs`, `CensusRead::TouchNormal`):
  the cosine between a face's normal and the touch's plane, asked past `½`
  either way. Neither way is `ConesUnread::Unbuilt`, which
  `InteriorsUnread::refusal` reads as a limit that no tolerance moves. This
  is the strongest of the three: it is right where the plane is not the
  faces' own, and wrong where the box was too wide to say.
- **`Parting::read`** (`crates/geom-brep/src/curve_pair/kind.rs`,
  `EdgePairPose::TouchAlike`): whether two conics run alike at their touch.
  Neither way gives no parting, and the candidate's root is `Root::Unread`.
- **`touch_holding`** (`crates/topo/src/census/curved.rs`, `CensusRead::InTouchArc`):
  whether a parameter is inside a touch's arc. Neither way is
  `Unplaced`, which the corner reads as undecided, so the finding says so, and the record still
  does not.

**What it can cost.** A reader that takes the record's silence for "decided
at every member" refuses a leaf as final where a split would settle it. The
subdivision driver bisects on a refusal it cannot prove definite
(`classify_replay` in `crates/editor-core/src/drive.rs`), which may hide
this; whether these three reach it that way was not traced.

**What is needed.** Where neither way is shown, the reading goes on the
record with the refusal: `k_stats::prove_one_sided` and `OneSided::rests`, or
a `Wanting` over both ways. One reading of the sign serves both ways in
`Parting::read` and `touch_holding`. `touch_shares` should also tell a plane
that is shown not to be the faces' from one that is not shown either way.

---
id: a-kept-crossings-reach-leaves-crossing-unread-blocked
kind: issue
title: A kept crossing's reach leaves CrossingUnread blocked though a band moves it
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [the-crossing-reach-left-second-homes, the-walks-unclosed-and-stretch-end-arms-have-no-row]
---

Filed by PR 9241's second fix pass (work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md), 2026-12-14: what that unit leaves.

## CrossingUnread's class

`crates/topo/src/region.rs` `landings` files every `MeetFault::Unsettled(Unsettled::Reach)` window as `RayFault::Blocked(RegionRefusal::CrossingUnread)`. At rest it stands `Refusal::Unsettled` (`crates/topo/src/solid_contain.rs` `PointInSolidError::refusal`, as `geom_brep::roots::Unsettled::Reach` stands in `crates/geom-brep/src/roots.rs`), and `RayFault::Blocked`'s doc (`crates/topo/src/ray_walk.rs`) names it as the one blocked fault a band may move. Its producers:

- the ring composite's walk with no speed bound (`crates/geom-brep/src/curve_face/composite/walk.rs`, `sup_speed(..).ok_or(Unsettled::Reach)`), a genuine limit;
- the end rule's `Reads::Neither` (`crates/geom-brep/src/curve_face/cross.rs`, `clear_of_ends` false, `PlaceWhy::Reach`);
- two roots apart at some candidates (`cross.rs`, the pair reading in `place`, `PlaceWhy::Reach`);
- a crossing against a crease (`walk.rs`, `settle`, `Reads::Within | Reads::Neither` on `AT_CREASE`).

The last three have a bounded reach that straddles, and a looser band moves each; read through the straddle they would be in band (`region::reached`, `RayFault::InBand`) with a margin. Filed `Blocked`, they outrank an in-band reading with a margin (`geom_core::ladder::Evidence`), so a walk holding both shows the user the one with no margin.

Why the unit fell back: carrying a straddle's margin to `landings` means `Along::decide_every` (`cross.rs`) answering a diagnostic in place of `Reads::Neither`, and that reader is shared with the booleans (`own_place`, `topo::boolean::face_reading`) and the storing door. The text the unit ships is true of every producer.

Rows: the end rule and the crease are pinned (`crates/topo/src/ruled_region_rows.rs` `a_crossing_the_kernel_could_not_place_blocks_the_path_on_its_edge`); `sup_speed` none and two roots apart have no built row.

Measured (the unit and both delta reviews reproduce it exactly): a sine-`10⁻³` crossing `0.3` clear of a ruling's axis, its edge's span end scanned over 40,000 steps of `10⁻⁹` from the crossing on, gives 5,000 `Blocked(CrossingUnread)`, 4,505 in band and 30,495 landings.

## The tour

Not measured. The whole-turn read on a circle leg (`crates/topo/src/region.rs` `Places::spread`) costs 140 more `landings` refusals over the 270 region rows (1,452 with a temporary switch restoring the bounded span, 1,592 without), no row's verdict moving but the torus row that pins it. The same count over `demos/tour` needs that switch rebuilt and two builds of the tour's own workspace; the unit's one attempt ran the session's disk allowance out (`No space left on device` compiling `editor-core`), and its fix pass did not repeat it.


## 2026-12-21: one sharer fewer

SPLICE's `one-owner-of-an-end` (PR 9688) deletes `cross::own_place`, so `Along::decide_every` is shared by `cross::place` (`clear_of_ends`), `topo::boolean::face_reading`, the composite walk and the storing door. The row is otherwise unchanged.

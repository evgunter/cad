---
id: a-kept-crossings-reach-leaves-crossing-unread-blocked
kind: issue
title: A kept crossing's reach leaves CrossingUnread blocked though a band moves it, and two end arms and the several-roots arm unpinned
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [the-crossing-reach-left-second-homes]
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

## Arms no row reaches

Each states its reach and gives its reason at the site; a mutant dropping it is green.

- **The walk's steep unclosed end arm** (`walk.rs` `near_end`, `closed` refusing on `BRACKET_SIDE` with the end ON): arc = its run × the piece's top speed + the band's reach past the end. Instrumented `f64` scans of straight splines crossing a ruling's plane near their end (sines `1` to `10⁻⁵`, `10⁻¹¹` to `10⁻⁶` short of the end and past it) never reached it: the walk closed a bracket each time.
- **The walk's stretch end arm** (the end's sign not proved, its stretch's chord read zero): arc = the stretch × the piece's top speed + the band's reach past the end. `prove` leaves a sign unproved only where an enclosure straddles zero, so it is an `Interval` case; the unit's rows run at `f64`.
- **A joined end over several roots** (`crates/geom-brep/src/curve_pair/on_surface.rs` `reach_of`): the whole span's length, the run's hull being carried on the value channel only. No row joins several roots at an end. Tried: quadratic splines dipping across a ruling's plane twice within `10⁻⁹` to `10⁻⁶` of their end (curvatures `10⁻³` to `1`, the end on either half of the axis), on the cylinder door `ruled_region_rows` builds; each was set aside in band, and an instrumented `reach_of` never reached the several arm. `geom-brep`'s `end_rule_rows::the_roots_at_one_end_are_one_meeting_by_the_run` joins several stated roots at the cross level, below `reach_of`.

## The tour

Not measured. The whole-turn read on a circle leg (`crates/topo/src/region.rs` `Places::spread`) costs 140 more `landings` refusals over the 270 region rows (1,452 with a temporary switch restoring the bounded span, 1,592 without), no row's verdict moving but the torus row that pins it. The same count over `demos/tour` needs that switch rebuilt and two builds of the tour's own workspace; the unit's one attempt ran the session's disk allowance out (`No space left on device` compiling `editor-core`), and its fix pass did not repeat it.


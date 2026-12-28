---
id: a-selection-at-a-dual-refuses-as-uncertified-on-the-certification-lane
kind: issue
title: A loop's winding and a face's material sign are selections, yet a dual refuses them as uncertified: both ride the certification lane
status: open
opened: 2026-12-11
priority: P2
cost: M
---


Filed by `oneround/certified-role`. This is the conflation that unit
removed from a volume's role read, one reading over: a selection read
through the certification lane, so a dual, whose lane
(`AtRestPolicy::QuadLane = geom_core::NoLane`) holds no values,
gets no answer. DL5.3 (geom-core README) takes a selection at a dual
on its value alone, and DL3 gives the finding to the base scalar on
the value channel.

- `topo::loop_winding`, `enclosed_winding` (in its `AtRestPolicy`-generic
  impl): `T::quad_lane().ok_or(Unwound::Uncertified)?`. At a dual every
  planar winding the lane would read is `Unwound::Uncertified`, a
  refusal the base build does not make.
- `topo::props::QuadLaneOf::material_sign`, read by
  `topo::validate::tier3_local_checks_marked`'s `lane_side`
  (`<T as AtRestPolicy>::quad_lane()?`): at a dual a cylinder or sphere
  face whose trims no closed form reads is left exempt.
  `props.rs` is BOXFINISH's, MEASUREDOOR's and TALLY's ground, and
  `validate.rs` BOXFINISH's, MEASUREDOOR's, ONEDOOR's and RESTFRONT's.

The answer is the base's read on the value channel. Like the role
read, it needs the selection's inputs at the base scalar (for the
winding, the loop's steps and carriers; for the material sign, the
face's surface, loops and held points). So it shares the blocker
`a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map`
(BOXFINISH) wherever a value view does not reach them. Not measured:
whether any production dual build reaches either refusal.

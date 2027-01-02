---
id: a-union-just-off-a-touch-answers-by-the-order-of-the-joins-segments
kind: issue
title: A union whose parts stand just inside the tolerance of a touch builds or refuses by the order of the join's segments
status: open
opened: 2027-01-02
priority: P2
cost: M
---

**Found** by the review of PR 11986 (its table of touched plugs) and reduced by the lane. `f64`, ε 1e-9, main at
08cc072b764.

**Two documents**, each a union of a lump with the plate that it stands on. All are prisms along `z`; a side with a bulge is
marked after the corner that it leaves. The outer circle is two arcs of radius 3.4 about the origin from (3.4, 0), the plate
`[-4, 4]² × 0..1`. The lump, `z` 1..2, is the circle less the hole, united with the plug. Each side of the plug is 0.9 ε off
a touch with a side of the hole, at 63 hundredths of its length.

| | plug | hole |
|---|---|---|
| bent | (1.43300473368841, 0.443280309992009) 0.12, (-1.43300473368841, -0.443280309992009) 0.12 | (1.37094549028953, 0.643900972708387), (0.491467437770341, 0.391350920035229), (-0.961341860293621, -0.158981604235994), (-1.49506397708729, -0.242659647275632), (-1.37094549028953, -0.643900972708386), (-0.491467437770341, -0.391350920035229), (0.961341860293621, 0.158981604235994), (1.49506397708729, 0.242659647275632) |
| straight | (1.43300473368841, 0.443280309992009), (-1.10039437629473, 1.01937834812151), (-0.332610357393684, -1.46265865811352) | (1.37925985236534, 0.617022900428462), (-0.0196751818740441, 0.792234796065983) -0.127017, (-0.298349083972189, 0.855605580260228), (-0.976801319918978, 1.1527940758889), (-1.22398743267047, 0.885962620354125), (-0.676257868218103, -0.413156605359993) -0.127017, (-0.591801626138989, -0.686180676045846), (-0.509948295092504, -1.42233179544446), (-0.155272419694865, -1.50298552078259), (0.695933050092147, -0.379078190705989) -0.127017, (0.890150710111177, -0.169424904214381), (1.48674961501148, 0.269537719555557) |

`lump ∪ plate`, with the join's list in each of its turns, both ways (`topo::join_segments_in_order`):

| | builds | `FaceCutApart` | `JoinedTouchUnsettled` |
|---|---|---|---|
| bent, 24 orders | 6, at 99.895137 | 18 | 0 |
| straight, 34 orders | 0 | 28 | 6 |

- `FaceCutApart` is `Unread(Escalated)` of `topo::AtRestRead::PinchCornerTurn`, on a margin of 1.43 ε (bent) and 2.43 ε
  (straight).
- `JoinedTouchUnsettled` is `CensusUndecidable`, a curved face of one part within reach of the other.

The straight one answers so on main too, order for order. Of the bent one's 18, main has 14, and the other four refuse
`RingHomingAmbiguous` there.

**How many**: of 5,040 operations on 840 such lumps, each side exactly touched or 0.3, 0.9 or 30 ε off, in the join's own
order and three others, 62 go by the order: 32 as the bent one, 30 as the straight one. All are unions with a plate that the
lump stands on, and all are 0.9 ε off. On main 46 of them do; the other 16 refuse `RingHomingAmbiguous` in all four. At
0.3 ε, and where they touch exactly, no order changes an answer. At 3 ε the lump itself is refused.

**Kin**: `a-post-in-the-band-of-a-side-refuses-the-slab-in-three-of-four-orders` (SECTARMS), at 0.9 ε too, goes by the order
in which three parts are united.

**Not traced.** The likely cause, not confirmed: the order decides which records the join leaves at the touch, and
`boolean/cut_apart.rs` reads only the places that a record states.

**Done when** each of the two answers alike in every order: one sound body, or one refusal that says the parts stand in the
band of a touch.

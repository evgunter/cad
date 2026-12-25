---
id: an-end-far-out-reads-in-the-gap-at-f64-where-its-box-decides-it
kind: issue
title: An arc's end some 700 m out reads in the band's gap at f64, where a box about it reads it on the other curve
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**A box closes and a member of it is left open, or refuses**, on `SpanRead::On`
(`crates/geom-brep/src/curve_pair/span.rs`): whether an arc's end is on the other curve. The
box decides it. At `f64` the foot's distance is bounded only by `[0, 3.36e-8]` m, across the
gap of ε = 1e-9 (`geom::CarrierRead::Gap`, an enclosure at a point).

**The pose.** Two ellipses about one centre,
`(-736.0024608196002, 0.05131862880518147, -306.5780660831888)` and
`(-736.0024608194298, 0.05131862841764811, -306.578066083598)`; axes
`(-0.2894390364425834, 0.6581853269550686, 0.6949943305986304)` and
`(0.1006374431748839, -0.9651311837758996, -0.2416483046382749)`; one zero direction
`(0.9231438422180471, 0, 0.38445473930607393)`; semi-axes 797.3206475544089 by
283.25784122025357 and by 547.481085000404; spans `(-2.436382096463059, 2.026841582516088)`
and `(0, 2.6716070374887058)`. The first moves along its axis by ±1.17e-12. Over the box
they meet once, at the second's start, with nothing open. Both members at ±1.17e-12 and the
middle refuse.

**Seldom, and only drawn.** Of 36,000 drawn pairs of conics over boxes, a few hold such a member, all
read so far with radii past 600 m. The ends are read before the two conics' question
(`curve_pair::by_either_way`), so which conic is read across is no part of the open end. No wrong
answer is known: a member that does not build at `f64` refuses there. The row
`a_box_with_nothing_open_records_as_its_members_by_either_way` passes such a member by whole.

**A member may then refuse on a reading of the question itself.** An end left undecided is not
divided out of the pose, so the pose is another than its box's. In one drawn pose
`SpanRead::On` is open at the member and its refusal is
`Unsettled(Meter { row: EdgePairPose::Basin })`, by either way, where the box closes: two ellipses
nearly in one plane, 906.396 by 277.192 and 0.159801 by 0.0448105. That the open end is the cause
is by reading. It is the first pose that `hunt_refusing` prints at `CAD_FUZZ_SEED=0x408`
(`either_way_rows/review_hunt.rs` on `review/either-conic`).

**First step:** why the foot's bound at `f64` is wider than the box's (`geom::Curve3::foot`),
and whether a closer polish or a tighter bound closes it.

**Closes when** the pose above reads its ends at `f64` as its box does.

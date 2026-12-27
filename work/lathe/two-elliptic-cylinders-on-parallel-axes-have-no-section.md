---
id: two-elliptic-cylinders-on-parallel-axes-have-no-section
kind: issue
title: A round rod that touches a leaned post along a ruling and crosses it along two others does not combine with it
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots, an-elliptic-cylinder-has-no-section-with-a-curved-surface]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` and
`an-elliptic-cylinder-has-no-section-with-a-curved-surface` on 2026-12-24.

**Two walls ruled along one vector meet in rulings**, through the common points
of their sections, and the pair lists them (`CcStance::Abreast`,
`crates/geom-brep/src/pair_section/abreast.rs`). The count is the certified
walk's along the one section on the other wall; two posts leaned one way, one
through the other's flank, inside it, about it and clear of it, combine in all
four ways, and with a bore
(`crates/sweep/tests/two_walls_leaned_one_way_combine.rs`).

**A touch is listed as two round walls' is.** Where the walk leaves a stretch,
the section is shown to turn there once, and stands on the wall at the turn to
the band's zero: one tangent ruling, beside whatever crossings there are, and two
of them where an oval touches a round wall about it at both ends. Two crossings
nearer each other than the band sees are one touch, on a round pair as on this
one. Nothing in `topo` reads the pair otherwise than a round one: a tangent
ruling is an open component that the region cuts.

Two leaned posts that touch, from outside and from inside, the second past both
the first's caps and ending between them, combine in all four ways at each of the
three tolerances.

**What is left: a touch beside two crossings.** The pair's section lists the three
rulings, and the Boolean refuses at its glue door: the door that states the line
two walls touch along (`elliptic_walls_locus`, `crates/geom-brep/src/locus.rs`)
promises that neither wall lies on both sides of the other, and states none here.
No two round walls make the pose. A round rod in the flat end of a leaned post
does (`a_rod_that_touches_a_leaned_post_beside_two_crossings_refuses`,
`crates/sweep/tests/two_walls_leaned_one_way_combine.rs`).

**What refuses besides, by name:** a touch where the two sections all but
osculate, since more than one turn can stand in the stretch; and at the enclosure
scalar, a touch at the least tolerance, where an enclosure of no gap at all is as
wide as the band.

## Done when

The rod above combines with the post in all four ways, against the common area of
the two sections by the post's length.

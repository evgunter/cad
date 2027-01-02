---
id: a-drafts-hole-test-adds-two-corners-stand-offs-and-refuses-a-body-within-eps
kind: issue
title: A draft refuses a prism with a hole whose cap is stored more than half an ε off: the hole's place is read off a plane through a corner
status: closed
opened: 2026-12-27
closed: 2027-01-02
branch: oneround/hole-test-reads-the-face
priority: P1
cost: E
---

`point_in_loop` (`crates/topo/src/containment.rs`, `certify_plane`) asks that a
loop and the point asked about lie on one plane, and takes that plane through
the loop's first vertex. A body holds each corner on the face's plane to ε, so
two corners on opposite sides of it may stand up to 2ε apart, and the reading
is then in the band (`LoopRead::Plane`). The face is within what a body may be.

**Who meets it.** The draft door asks it of every changed face with a hole
(`draft.rs`, `rings_nest`), and refuses as `PassUnread`. Before PR 11883 the
draft put the corners back on the cap's plane first, which hid it; now a corner
keeps what it stood off a plane that holds. Other callers of `point_in_loop`
were not looked at.

**Ordinary parts reach it** (PR 11883's review, round 2). Three plates 1 m wide
stand side by side, the first with a square hole, their heights 0.5 to 0.9 ε
apart. The union reads the three tops as one face, which stands that far off the
outer two's corners, on opposite sides. Its end wall, drafted about the floor by
0.05 rad at ε 1e-9, is refused from 0.55 ε, and built by main. Main refuses the
same body on its other two walls, by the same read. With each height written as
a sum of terms rounded to nine decimals of a metre:

| terms | bodies that glue | bodies with a draft lost against main |
|---|---|---|
| 1 | 150 | 0 |
| 2 | 115 | 4 |
| 3 | 111 | 7 |
| 4 | 84 | 11 |

The body as code is at the end of `review/planar-corner-solve/report-2.md`, at
`45b7268365`. 1,500 chains of drafts, offsets, splits and chamfers on one prism
with a hole reached a stand-off of 8.6e-6 ε at most, so it takes a union, or
another reading of two planes as one.

**One body.** A unit box 0.5 high with a square hole through it, its top's plane
tilted about its middle so that it stands 0.9ε above one side's corners and
0.9ε below the other's, its four outer walls drafted 0.1 rad from the floor. It
is a body at rest. The draft reads 1.8ε and refuses, at each ε. It builds
without the hole, and with the hole at 0.4ε. Main at `63f2a17db78` builds each.

**How often.** 3,000 random drafts at each ε, on prisms stored up to 0.9ε off:

| ε | built on main, refused with PR 11883 | refused on main, built with it |
|---|---|---|
| 1e-9 | 34 | 237 |
| 1e-6 | 39 | 9 |
| least | 24 | 943 |

All 97 are of this class. The least stand-off among them is 0.53ε. On a face
that the draft leaves it needs a corner more than half an ε off, since two have
to add to more than one. A drafted wall that has the hole itself is reached from
less: its stand-off grows by cos(new)/cos(old) first. One leaned 0.7 rad and
drafted upright is refused from 0.40ε.

**In the review's family of prisms 16 of 115 lost drafts are not this**, and the
cure does not reach them: ten read `MovedWallSide` in its band, and six, at the
least ε, refuse a re-description by an enclosure that straddles ε. All were
stored 0.84ε off or more.

**The cure.** Each corner and the point asked about are read against the plane
that the caller hands (`certify_plane`), which every corner is on to ε. Who hands
one, and what puts the loop's corners on it:

| caller | plane | what puts the corners on it |
|---|---|---|
| `draft.rs`, `rings_nest`; `turned_over`, which names a wall in a refusal | the face's own | the body is finished: its corners are on their faces to ε |
| `shell/outline.rs`, `holds` | the pair's face's own | the same |
| `chord_join.rs`, `side_of_run` | the face's own | not shown: the body is in the middle of a boolean, and a corner made where two edges meet may be ε off one whose own ends are ε off the face. The furthest that the review measured is 0.991 ε, in 5,848 calls. One past the band's zero would be refused |
| `splitting/section_loops.rs`, `nest`, for the split, for `finish.rs`'s `record_islands` and for `section.rs`'s `plane_section`; `finish.rs`, `nest_slit` | the split's | `classify_vertices` decides an old corner's offset zero before it is ON, and `insert` puts a new one at an edge's crossing |

No caller outside the tests was seen to hand a plane that is off its loop. Test rows that
handed an axis through another point now hand the plane itself.

Done: the body above and the three plates draft on every wall at each ε, and the
plates shell through their top and split beside the hole, which were refused too
(`sweep`'s `a_draft_reads_a_hole_on_its_face`), and a loop or a point that is off
the plane past the band refuses
(`a_loop_and_a_query_are_read_on_the_plane_that_is_handed`).

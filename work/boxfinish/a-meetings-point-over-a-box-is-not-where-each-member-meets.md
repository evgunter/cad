---
id: a-meetings-point-over-a-box-is-not-where-each-member-meets
kind: issue
title: Over a box a meeting's point is the curve at one parameter, and a member's own crossing can lie outside it
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-crossing-read-beside-its-root-lies-past-the-band-from-it, which-conic-is-read-across-the-other-parts-a-box-from-its-members]
---


**What a meeting's point promises over a box is not said, and a reader that decides at
it may take it for more.** At an enclosing scalar the polish is `f64` structure: it moves
by the brackets' midpoints and hands on a parameter that is one number
(`crates/geom-brep/src/curve_pair/polish.rs`, "At an enclosing scalar the search is `f64`
structure"). So the point (`Meeting::point`, `crates/geom-brep/src/curve_pair.rs`) is the
first curve at that one parameter, over the box. A member's crossing slides along the
curve as the box's parameter moves, and the enclosure does not follow it.

**Measured** on 6,000 drawn pairs of conics at ε = 1e-9, each over a box, for the boxes
that leave nothing open. Five members of each are read at `f64`, by the box's own way
and by the other (ledger row F33). Points of crossings inside both spans:

| seed | read | outside the box's enclosure | inside |
|---|---|---|---|
| 1 | the box's way | 626 | 484 |
| 1 | the other way | 617 | 478 |
| 2 | the box's way | 658 | 477 |
| 2 | the other way | 656 | 469 |

The worst is 1.8e-8 m outside, of a box whose enclosure is 5.6e-10 m wide. That is past
the band's zero. An instance, and no ceiling: it grows as the crossing gets shallower. A
meeting at an end of a span is off by rounding alone (1e-12 m at most). The parameters
(`Hit::On`) are off alike. Which way a pair is read is no part of it: at one member the
two differ by 5.5e-11 m at most.

**The same at a point scalar**, where the search stops short of the root, is
`work/onecopy/a-crossing-read-beside-its-root-lies-past-the-band-from-it.md`.

**Not known:** whether any certificate is wrong by it. A leaf is wrong where a reader
decides at the point over the box, and a member's own crossing would be decided
otherwise.

**One reading that disagrees by itself.** `touch_on_glued_locus`
(`crates/topo/src/boolean/reduce.rs`), driven alone at the point of a crossing beside the face's
edge, answers one way over a closed box and another at a member: no landing against one
inside, and the reverse. Its caller, `curved_face_arm`, asks the face's boundary first, and
there box and members answered alike in 65 of 65 poses. So no certificate was wrong by it.

**First step:** the list of readers that decide at a meeting's point or parameter at an
enclosing scalar; for each, whether a member's own crossing would be read the same; and
one drive aimed at the worst of them. A leaf found to certify with a member built
otherwise makes this a P0.

**Closes when** `Meeting::point` says what it promises over a box, and every reader that
decides at it is shown to ask for no more.

## Read 2026-12-26 (nothing run)

**The start of the list of readers**, from a text search for `m.point` in `crates/topo/src`. It is not complete: a
reader that names its meeting otherwise is missed, and `geom-brep` and `sweep` were not searched.

Decide at the meeting's own point:

- `census.rs`, `meeting_witness`: at a crossing it reads one face's normal at `m.point` (`normal_at`), and then
  whether the two faces' cones meet there (`cones_meet`). The answer is a `bool`, so this is the reader most like the
  one that this row fears.
- `boolean/reduce.rs`, `first_landing`: `landing` places each touch of `span_on_locus` in the face's trim
  (`placement_on_carrier`). It is the reader under `touch_on_glued_locus`, which is measured above.

Hand the point or the parameter on, and what is decided there was not followed: `loop_crossing.rs` (`meeting`, into
`touch`), `census/curved.rs` (`meetings_of`, the point and both parameters), `rim_wedge.rs` (`crossings`),
`boolean/slit.rs` (`crossing_named`, the point and the parameter), and `census.rs`'s `ContactPlace` list
(`of`).

Decides nothing at it in a shipped build: `census.rs`'s `edges_meet`, whose `PointMeeting` keeps the point only
under `test` or `test-support`.

**Next step:** likely the drive aimed at `meeting_witness`, with a shallow crossing of two edges over a box.

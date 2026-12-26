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

**What it promises is said** at `Meeting::point`: at every member the point is
within the zero of both curves. Which of them it is a point of is not promised: at the second curve's
end it is that end, up to the zero off the first. A member's own meeting is in the same stretch. So a reader may
ask which side of a third thing the point is on only where that thing is decided clear of the
second curve over the box, and otherwise asks it of the whole stretch (`curve_pair::own_meeting`).

**The readers that decide at it at an enclosing scalar:**

| reader | the third thing | who settles it |
|---|---|---|
| `census::point::edge_on_tangent_line` | the boundary of the touched face | nobody did: in 17 of 26 closed boxes of a drive a member answered otherwise. It asks the whole stretch now |
| `boolean::reduce::first_landing`, for `touch_on_glued_locus` and `touch_inside` | the same boundary | the log, and not the answer: the arm reads the face's boundary first, and one that it leaves open leaves its escalation, so the box does not close. Where that reading leaves none it is not held: `a-landing-off-the-glued-locus-reads-past-a-boundary-that-logged-nothing` |
| `boolean::slit::divide` | a vertex resting on the divided edge | by reading: an operand's own gate, or the sweep of vertices against edges, has decided it clear of the crossed edge |
| `loop_crossing`, a crossing with a decided angle | the two curves' sides | the crossing's window, which keeps the sine's sign over the stretch |
| `loop_crossing`, no decided angle | the same | not shown: `a-loops-side-at-a-meeting-of-no-decided-angle-is-read-at-the-boxs-place` |
| `census::meeting_witness` and `materials_meet`, whether two faces' cones meet at a crossing | the two edges themselves | by reading: they ask it of a crossing with a decided angle, and two half planes whose edges cross share a sector at every place of the stretch |
| `census::ContactPlaces::of` | the faces of another body, through `faces_bounded_at` | nobody, and no box reaches it: its one caller is `editor-core`'s check at rest, at `f64` |
| `census::rest_place` | both faces | by reading: the region lane certifies the point itself inside both, and asks nothing of where the edges cross |
| `rim_wedge::crossings`, `census::cuts_of` | the pieces between two meetings | by reading: a piece is decided at its middle, and only where that is clear of the boundary |

`touch_on_glued_locus` driven alone, with no such question before it, does answer one way over a
closed box and another at a member. No reader needs the point exactly on the first curve: one that
splits an edge at the meeting certifies both halves against it within the band.

The point goes on to a report, and decides nothing, in `census::pair_curved_edge_edge`'s witness, and in
`edges_meet`, which keeps it in a test build only.

A curve's meeting with a face is another type, and has a row of its own:
`what-a-curve-and-a-faces-meeting-promises-over-a-box-is-not-said`.

**The writers of an edge-face record on a curved face**, which that census reading confirms, and what
keeps each from handing on one whose edge meets the face's boundary among a member's places:

| writer | guard |
|---|---|
| the boolean's landing (`curved_face_arm`), and the merge that makes it the edge's | it asks first whether the edge meets the boundary. A boss's slanted edge across a disc's ruling, the disc's rim in the stretch: 24 boxes at `Sym<Interval>` and 24 at plain `Interval` record as their 72 members do |
| the carry (`records::landings`), where an operation divided a cell | it confirms each piece by the census's reading, which asks the whole stretch |
| fillet, chamfer | `BlendDecision::FaceClearance`: both refuse in every pose driven, at `f64` |
| draft | `untouched_records` refuses a record on a face it changes |
| shell, `merge_faces` | the carry's |
| the offset door (`replace_face`), for a caller that carries records through it | **no guard named**: it hands on a record unread where the carrier kept its geometry. No document node was found to reach it so |
| a record written by hand, or re-keyed by a graft | none, and the census's reading is what confirms it |

**Closes when** the reading that asks the whole stretch is on main.

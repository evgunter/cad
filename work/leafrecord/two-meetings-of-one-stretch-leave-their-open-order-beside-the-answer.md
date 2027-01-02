---
id: two-meetings-of-one-stretch-leave-their-open-order-beside-the-answer
kind: issue
title: Two meetings of one stretch that a box leaves in no order leave that reading open beside the answer
status: open
opened: 2026-12-25
priority: P2
cost: E
---


**`stretches` (`crates/geom-brep/src/curve_pair.rs`) lists the meetings along a span, and
lets two of one stretch stand in an open order** (its doc: "Two of one stretch may stay in
an open order"). The order is read by `compare`, which is `geom_core::k_stats::param_order`
under `MeetRead::Order` with the undecided case answered `None`. That reading puts its
escalation on the record. So a pair whose meetings are all found keeps one reading open,
and a leaf that holds it does not certify.

**Nothing rests on that order.** Only neighbours of different stretches are asked about,
and every two of those are put in a decided order (`decided`, which escalates). Where a
third meeting is decided to lie between the two, the code asks for their order again
through `decided` and refuses on it. So the reading of two of one stretch picks which is
listed first and nothing else, and it can go off the record whole: its verdict too, which
a member decides and a box does not.

**Read, not measured in a document.** Among 12,000 drawn pairs of conics over boxes
(±1e-13 to ±1e-5 m, ε = 1e-9) no answer kept `MeetRead::Order` open. Two meetings of one
stretch need an end's run joined to a second meeting (`joined_to_ends`), and that draw
seldom has it. `before` reads the same way in `run_from`, where the order picks which
meeting is asked first: whether that rests on nothing was not looked at.

**Closes when** a pair with two meetings of one stretch, over a box that leaves them in no
order, answers with nothing open, and records as its members do.

## Read 2026-12-26 (nothing run)

Does the order that `before` reads in `run_from` rest on nothing? By reading, no.
`run_from` (`crates/geom-brep/src/curve_pair.rs`) sorts the meetings by distance from the
end, then asks `run_joins` of each in turn and stops at the first that does not join.
An undecided `before` reads as false, so the later of the two in `hits` is put behind.
If that leaves the farther one first and its run does not join, the loop breaks and the
nearer one is never asked, though it might join. So this order can change which meetings
are joined, unlike the order inside one stretch in `stretches`.
Next step: taking `MeetRead::Order` off the record at `run_from` needs its own argument,
or a loop that does not stop between two meetings in no order. The cure for `stretches`
does not cover it by itself.

## Driven 2026-12-26 (on main at e0cfd50b5d2)

**At plain `Interval` it is met; at `Sym<Interval>`, the scalar at which a leaf is certified, it was
not.** That is why it is P2. No leaf is certified at plain `Interval`
(`a-document-can-still-be-built-over-a-parameter-box-at-plain-interval`).

**The pose.** A short arc lies whole in the zero of a long line, and the line slides along itself by
more than half the arc's length. Both ends of the arc are meetings on the line, joined into one, and
each has a parameter that moves by the slide. For one: the unit circle's arc from -2.0e-6 to 3.4e-7 m
about its top, the line 6.4e-11 m under the top, slid by ±7.4e-6 m.

| scalar | draws | asked inside one stretch | left open |
|---|---|---|---|
| `Interval` | 60,000 | 41,824 | 4,018 |
| `Sym<Interval>` | 7,000 | 7,940 | 0 |

At `Sym<Interval>` the slide cancels in the difference of the two parameters, and so does an arc's turn
about its own centre. At plain `Interval`, `SpanRead::On` was open beside every answer that kept
`MeetRead::Order` open, so the cure alone would have closed none of them.

**What the draws did not contain**: splines, ellipses, two edges moving by two parameters whose
difference does not cancel, and whole documents.

**`before` was never left open.** `run_from` asks it where three meetings are listed. The `curve_pair`
tests ask it over 10,000 times, decided every time. The draws above never reached it.

**The cure, if it is wanted**: in `stretches`, read the order of two of one stretch by
`geom_core::k_stats::steer`, a pick off the record, since only which is listed first hangs on it. It
does not cover `run_from`. There the loop would ask every meeting whether the run joins it, in no order
and with no early stop, which may leave more `EndRunRead` readings open beside the answer.

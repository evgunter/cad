---
id: a-ray-clear-of-a-curved-edge-leaves-which-reading-cleared-it-on-the-record
kind: issue
title: a ray clear of a curved edge leaves which reading cleared it on the record, so a box and its members part
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P2
cost: M
pr: 11018
branch: attempts/curved-edge-sign
---


## The finding

`curved_edges::passes` (`crates/topo/src/solid_contain/curved_edges.rs`)
asks first whether the seed is clear of the edge's carrier, with
`k_stats::one_sided`, which leaves nothing on the record. A seed that is
not shown clear is carried to the ray's closest approach and read there
by `geom_brep::curve_pair::Span::read`, whose record stays. Where that
reads the point off, the answer is the same `Passes::Clear`, with one
decided verdict beside it, `geom_brep::SpanRead::On` Positive.

So a box whose clearance is undecided holds a verdict that its members,
each clear at the first test, do not. No decision turned and the side is
right, but a leaf that rests on such a ray is refused as parted. It is
the defect of
`the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts`,
in the solid's rays.

## Measured (2026-12-24, on main at faf799acdb and on PR 10504, alike)

`sweep`'s
`review_band_rays::review_a_box_that_answers_holds_its_members_curved_and_symbolic`
at ε 1e-6: one box of the fourth curved body, beside its line edge 14,
aimed from 17.9 ε to 10.9 ε off it, holds 48 verdicts where the members
that part from it hold 47. The one more is that `On`. At ε 1e-9 and
1.37e-12 no box of the row does it.

**No row holds this now** (2026-12-26). That row allowed the one difference, by
a `route` closure, and since PR 11280 it compares no ray's own verdicts, which no
leaf holds. What a leaf does hold is what the answering ray left open: that
PR's review found a `SpanRead::On` open beside the answer of a whole question
for 99 of 23,000 members beside a clean box, in a draw of its own that is not
in the tree. A fix here needs a row on the whole question.

No driven document has been found that parts on it.

## The fix

What a `Clear` answer keeps has to be the same whichever reading gave it.
Settle it with
`a-curved-edge-met-in-band-keeps-its-carriers-escalation-beside-the-answer`,
which is about the record of the same call where the edge is met.

## Closed (2026-12-25, PR 11018)

A clear answer leaves nothing whichever reading showed it, unless a
reading was left undecided beside it. A box some of whose seeds are past the
band and some not keeps that reading: past the band the seed is an answer of
its own (`a-ray-beside-a-curved-edge-reads-it-from-a-place-that-depends-on-where-it-started`).
The review row's allowance is gone,
and it compares whole records.

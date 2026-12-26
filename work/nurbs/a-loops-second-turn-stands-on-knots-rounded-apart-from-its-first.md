---
id: a-loops-second-turn-stands-on-knots-rounded-apart-from-its-first
kind: issue
title: A periodic loop's second turn stands on knots rounded apart from its first, so two views of one loop are two curves at a box scalar
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the designers of PR 10000 (SECT, 2026-12-23).

`geom::PeriodicNurbs3` stores a loop's base net, and reads a span past
the base turn on knots `fl(u_i + T)` (`clamped_view`, and the two-turn
opening). `u + 1` rounds for most knots, so the second turn is the loop
only to that rounding. The module's docs say so: two views' `Interval`
enclosures "can be disjoint".

O5 (`crates/geom-brep/README.md`) reads a loop's certificate for any
piece of the span it was proved over, and a piece may cross the turn. At
`f64` that is one stored loop, read twice, and the certificate already
charges no evaluation rounding there. At a box scalar it would be a claim
about one curve read on another. No box scalar marches a loop today
(`SsiLane::<f64>::marched`), so nothing is wrong yet: this is owed when
one first carries a loop, and hence P3.

**The fix proposed**: the fit chooses its knots, so it can put them on
multiples of 2⁻⁵² with period 1, where a whole-turn shift is exact. One
designer checked `u + 1` over 100,000 random knots: it rounded for 87 %
of them, and for none on that grid.

## 2026-12-23: the certificate reads its witness

`LocusCertificate::covers_curve` (`crates/geom-brep/src/locus_certificate.rs`)
reads a whole loop's certificate past the base turn at a scalar whose
witness is `Inexact`, and at an enclosure only on the turn itself, pinned
by `a_loops_certificate_covers_past_its_turn_at_f64_alone`. So a box
scalar that marches a loop derives there until this row's fix, and is
never wrong.

## 2026-12-25: most views whole turns off refuse at `Interval`

`clamped_view` moves the opening's knots on by whole turns of the period, held
in the scalar. At `Interval` a sum that rounds is a box, and the carrier's door
admits only point knots (`SplineError::CarrierKnotNotAPoint`), so the view
refuses, `PeriodicViewError::Insertion`. At 7 turns and a period of 1 that is
about 93 % of views (the review of PR 11080). It was so before that PR, which
moved only an end's own knot out of the question.

The fix proposed above ends it for a fitted loop, whose shift is then exact.
For any other it goes when a carrier admits a box knot
(`an-enclosure-carrier-holds-point-weights-and-knots`, INLANE). No box scalar
marches a loop today, so it stays P3 with the rest of the row.

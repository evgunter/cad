---
id: a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span
kind: issue
title: A chord's locus certificate is derived again at its join door: the carried component's SsiCertificate is taken on another net than the one the chord reads
status: closed
opened: 2026-11-20
priority: P1
cost: H
refs: [a-certificate-is-read-by-its-support]
branch: sect/certificate-over-a-span
pr: 10303
closed: 2026-12-24
---


Found by `a-certificate-is-read-by-its-support` (branch
`sect/certificate-by-support`, 2026-11-20), whose item 2 asked first
whether a carried section component's certificate covers a chord's own
carrier. It does not, so that item was left out of the unit.

## What is the same and what is not

- **The band and the limbs are the chord's.** The section table carries
  every pair at the operation's one band (`section_table::carried`,
  `held.band`), and the march certifies each branch with
  `certify::Limbs::All` against the pose's operands as given.
- **The net is not.** A closed loop is certified on
  `FittedR3::net` = `periodic.base_opening()` (`ssi.rs`). A chord on it
  (`chord_join::carried_chord_spec`, the `fitted_loop` arm) stores the
  periodic carrier over the chord's span, and every edge certificate
  reads `certify::ReadSpec::of` → `reading_of` →
  `PeriodicNurbs3::clamped_view((a, b))`, a knot-inserted net with its
  own rounded bits; only a span equal to the base domain returns
  `base_opening` itself. A seated component's span
  (`PairSection::seat`: `(at, at + turn)`) can straddle the base
  opening's end, where only a shifted copy covers it.
- An open component's chord is `chord_join::cut_arc` → `split_at`, a
  re-cut net; a chord leaving backward is that net reversed
  (`NurbsCurve3::reversed`) on the negated interval, and the partner
  operand's copy of a chord can run the other way, which is why ball ∪
  rod still takes 12 rung-3 calls on 8 chords, not 8.
- `edge_nurbs::analytic_rung3` cuts the carrier again for the tube
  (`edge_piece`).

So the component's limb-2 sup and tube bound the base-opening net, and
the chord's door reads another net. The same holds for a split edge or
a split pcurve row (`pcurves::site` "each child's certificate IS the
parent's"): a sub-span is a theorem about the parent's certificate, not
the parent's support, so each derives again today.

## What is open

Which of these a chord's (and a split child's) locus certificate rests
on, neither chosen:

1. **Charge the cut.** Keep the nets as they are, and restrict the
   component's certificate by a bound on `|view(t) − base(t)|` over the
   chord's span (the knot insertion's rounding, and for a run-back chord
   the reversal's, which is exact): new certification arithmetic, small.
2. **Read the parent's net.** An edge on a carried component reads the
   component's own net over its interval, not a re-cut one, so the
   restriction is exact (designer B's lean on PR 7182); this changes
   what every reader of such an edge evaluates (C4: "the net past the
   edge's ends is not the edge's"), and a seated chord that straddles
   the base opening's end still needs the shifted copy.

What either would remove: ball ∪ rod's 12 rung-3 derivations per
operation (counted; their share of the operation's 1.7 s at the default
ε was not measured), each over an arc the section already certified.

## 2026-11-21: re-banded P1

A blocker of `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
(P1), which is parked on it: the 12 rung-3 derivations this row would
remove are about 29 % of ball ∪ rod (−0.55 to −0.6 s at opt-level 2;
that row's 2026-11-21 section). Its design question is still open; weigh
it per `docs/prompts/designer.md` before a lane builds it. (SECT orchestrator)

## 2026-12-23: re-measured, the premise holds

Still 12 rung-3 derivations at the join per ball ∪ rod, on 8 distinct
inputs. They are 0.86 s: 4 % of main, and 14 % once PRs 9957 and 9707 are
in (29 % on 11-21). Numbers and method: the 2026-12-23 section of
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`.

## 2026-12-23: decided on PR 10000

Ev: yes. O5 (`crates/geom-brep/README.md`) has the rule: a certificate
over a span is read for any piece of that span. "What is open" above is
settled by neither of its options as written: a stored piece is the
**whole curve and a span**, so there is no cut to charge.

**What to build**

- `LocusCertificate` holds the curve, the span first proved, the pair,
  the band and its decision record, and answers whether it covers a
  question: same support bit for bit, span contained. Containment reads
  the parameters' outer ends, as the limbs do.
- `CarriedComponent` holds one wherever it holds a bare `SsiCertificate`
  today, with private fields, so that nothing re-spans a component and
  keeps a certificate for something else. `SplineArc::of_section` trusts
  a bare `Some` today and reads the certificate instead.
- An open component's chord stores the component's net and its span.
  `chord_join::cut_arc` goes.
- A curve run back is the same curve: the reversal is exact for a net and
  for a loop, so the partner operand's copy reads the same certificate.
- A split child holds its parent's.
- Limbs 2 and 3 are what carries over. The ends on their vertices, the
  witness, the contact class and check 4's crossing angle over the edge's
  own reach are still asked of each edge.

**What to watch**

- *The decision record*: a read replays the record of the proof it rests
  on. Pin that a split arc edge records alike at `f64` and over a box,
  with a split near the edge's end among the cases.
- *The re-proving pin* in test builds proves a certificate again on its
  own span and not on the question's. For one born in the march it
  compares the outcome only, since the march used an extent that only the
  search knew.
- *A short, shallow chord*: limb 3's margin is scaled by an extent, the
  operation's in the march and the edge's own at its door. Such a chord
  can refuse when derived and pass when read, and check 4 is what still
  asks whether it is too shallow. Pin it.
- *Cones*: the march reads the double cone and the edge door one nappe.
  Settle that the claims agree before a cone's chord reads its
  component's certificate, or leave cones deriving, with a row.
- *Loops at a box scalar*: a view past the base turn stands on rounded
  knots, so a loop's certificate is read this way at `f64` only, which is
  where loops are marched
  (`a-loops-second-turn-stands-on-knots-rounded-apart-from-its-first`).
  `periodic_nurbs`' module doc says that nothing rests on two views
  agreeing. Now something does.
- `read_or_derive`'s doc credits Ev with the replay rule. It was the
  orchestrator's.

## Closed

Closed by PR 10303. A chord stores its component's whole curve and span,
and reads that component's certificate; a split child and a curve run back
read the same one. Two cases are left and marked *Not yet* at O5: a
spline wall
(`a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again`)
and a cone (`a-marched-sections-edge-on-a-cone-is-proved-again`).

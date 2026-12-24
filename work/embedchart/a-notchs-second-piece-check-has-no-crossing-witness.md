---
id: a-notchs-second-piece-check-has-no-crossing-witness
kind: issue
title: The notch's piece checks are all but redundant on a valid pair: dropping either stays green, and a crossing witness needs the spiric's other oval through a piece
status: open
opened: 2026-12-07
priority: P3
cost: M
---


## Finding

Filed by `embedchart/sharp-notch-two-piece`. Its departure arm
(`injective.rs`'s `notch_apart`) certifies a torus notch where both of
these part:
- the first piece, from the partner's presentation (`pieces_parted`);
- the second piece (`notch_wedge`, its zero the vertex alone), from the
  partner presented against the vertex alone, by a plane through the
  vertex.

Dropping either check (the reviewers' MUT_P1, MUT_P2) stays green on
every row in reach, the unit rows included. The fast row
`a_notch_is_certified_where_its_one_run_is_not_read` certifies a true
pair, so it reads the arm and not a crossing.

## Why (reviewer A on PR 8681)

Each check is all but redundant on a valid pair:
- `first_order`'s wall-image gate makes the partner a plane: across a
  shared spiric, a pair neither of whose faces is a plane refuses.
- The one plane holding the shared spiric `E` is its cutting plane, and
  it meets the torus on the spiric alone.
- In the first piece's rectangle `G` that is `g` (`E` continued), plus
  the spiric's other oval wherever that passes through `G`.
- The first piece meets that plane on `g`: on `E`, which is the shared
  cell, or on `Econt`, which lies outside the partner's face, bounded by
  `E` at the vertex.
- The second piece is off `g` but at the vertex.

So off the shared cell, either piece meets the partner's face only where
the spiric's other oval passes through that piece and the partner's
face reaches it there. The ovals are a positive distance apart, so a
deep cell at the vertex never holds the other. That case is what the
checks keep sound. It is `notch_apart`'s doc.

## What would be a witness

A plane face holding a torus notch's spiric that reaches the spiric's
other oval inside one of the notch's pieces within one cell of the
vertex. That needs a cell wide enough to hold both ovals near the notch.
No body built by a boolean is such a pair, since its faces do not cross,
so the witness is a hand-built departure fixture with tier-3 facts
(`presentation_rows`' `fat` module has the notch and its end square). It
is kept at P3: nothing measured reaches the case.

## On a cylinder both checks have one (2026-12-24)

`present_notch` also reads a cylinder's corner, whose partner may be another
cylinder. Two equal cylinders crossing square meet in a second conic, which
passes the shared one where the two are tangent. Two faces that both hold it
there cross. `cylinder_notch_rows`'
`a_cylinders_notch_parts_the_partner_it_leaves_room_for` has such a pair for
each check, certified without it: "crossing the first piece" and "crossing the
second". `Pose::meet` finds the crossing by walking both conics. On a torus,
this row's subject, nothing has changed.

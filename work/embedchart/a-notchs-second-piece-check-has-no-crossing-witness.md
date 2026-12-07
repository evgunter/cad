---
id: a-notchs-second-piece-check-has-no-crossing-witness
kind: issue
title: The notch's second piece is parted from its partner by a plane through the vertex, and no row reads a crossing there: dropping that check stays green
status: open
opened: 2026-12-07
---


## Finding

Filed by `embedchart/sharp-notch-two-piece`. Its departure arm
(`injective.rs`'s `notch_apart`) certifies a torus notch where both of
these part:
- the first piece, from the partner's presentation;
- the second piece (`notch_wedge`, its zero the vertex alone), from the
  partner presented against the vertex alone, by a plane through the
  vertex (`planes_through`).

Dropping the second check makes `notch_apart` certify on the first
piece alone. That mutant was run, and no row in the unit's reach goes
red:
- the three presentation rows read `present_notch`, not the departure;
- every body row that reaches the arm is a true body, a boolean's
  output, so it reads `Embedded` either way.

A red row needs a hand-built departure fixture. Put a torus face with
the notch of `notch_corner` (`presentation_rows`) against a plane face
that shares the wall and passes into the notch's second piece off the
vertex, with tier-3 facts on both boundaries so the departure reads
them. That pair crosses, and the arm must not certify it.

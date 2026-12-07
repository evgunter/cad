---
id: a-notchs-second-piece-check-has-no-crossing-witness
kind: issue
title: The notch's second-piece check is all but redundant on a valid pair: dropping it stays green, and a crossing witness needs the spiric's other oval through the second piece
status: open
opened: 2026-12-07
priority: P4
---


## Finding

Filed by `embedchart/sharp-notch-two-piece`. Its departure arm
(`injective.rs`'s `notch_apart`) certifies a torus notch where both of
these part:
- the first piece, from the partner's presentation;
- the second piece (`notch_wedge`, its zero the vertex alone), from the
  partner presented against the vertex alone, by a plane through the
  vertex.

Dropping the second check stays green on every row in reach.

## Why (reviewer A on PR 8681)

The check is all but redundant on a valid pair:
- `first_order`'s wall-image gate makes the partner a plane: across a
  shared spiric, a pair neither of whose faces is a plane refuses.
- The one plane holding the shared spiric `E` is its cutting plane, and
  it meets the torus on the spiric alone.
- In the first piece's rectangle `G` that is `g` (`E` continued), plus
  the spiric's other oval wherever that passes through `G`.
- The second piece is off `g` but at the vertex.

So the second piece meets the partner's carrier off the vertex only
where the other oval passes through it. The ovals are a positive
distance apart, so a deep cell at the vertex never holds the other.
That case is what the check keeps sound. It is `notch_apart`'s doc.

## What would be a witness

A plane face holding a torus notch's spiric, reaching the spiric's other
oval inside the notch's second piece within one cell of the vertex. That
needs a cell wide enough to hold both ovals near the notch. No body
built by a boolean is such a pair, since its faces do not cross, so the
witness is a hand-built departure fixture with tier-3 facts. It is kept
at the lowest band: nothing measured reaches the case.

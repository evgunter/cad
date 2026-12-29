---
id: a-certified-range-does-not-say-what-stops-it
kind: issue
title: A certified range stops where a requirement fails or a wall breaks out and never says which: the side reads undecided, and it proves ground whose requirement already fails
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Met by the tour's `tolerance::spacing_range` (`demos/tour/src/tolerance.rs`),
which asks how far the holes of a plate may move. Measured at the default ε
on `plate::cut_plate`, over `half_spacing`, the radii held.

**A side that ends does not say why.** Inward the proof stops at the web's
asserted floor (0.05 mm), and outward at the plate's end (1.2 mm). Both sides
come back `NotDecided` with `Unproven::Unfinished` or `Unproven::Stalled`,
which carry a replay count or a width. No node is named. `Unproven::Depth`
and `Unproven::Floor` do carry the deciding node, so the search has it: a
one-leaf drive over the straddling interval names the assertion inward and
the `Subtract` past where the web closes. The scene therefore writes the two
limits by hand, and asks a second range with the floor lowered to show that
the floor is what stopped the first.

**"Proven" says nothing of the requirement.** The proof compares the
certifying rows, and `drive::certifies` leaves every `Assertion` out. So
ground on which a requirement definitely fails is proven like any other:

- the uncut plate with its floor set at 0.65 mm, over a web of 0.6 mm, already
  fails as drawn, and `certified_range` over ±0.01 mm answers that both sides
  reached the seed's end;
- a floor inside the seed does stop the proof, but only because the interval
  that straddles it is undecided.

`CertifiedRange::proven_offsets` says that "every decision the witness
recorded goes the same way", which a reader takes to include the requirement.

## Fix shape

Carry the deciding node on `Unfinished` and `Stalled` too, as `Depth` does.
Then either say on `CertifiedRange` that requirements are not part of the
proof, or answer for each assertion over the proven interval, as
`drive::assertion_at` does over a leaf. Which of the two is a choice about
what the question means.

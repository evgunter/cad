---
id: mutual-germ-pairs-are-ordered-by-chord-though-any-order-builds-the-same-join
kind: issue
title: A join's mutual germ pairs are ordered by their chords though any order builds the same join, so an L whose filleted corner's wall moves never certifies once cut
status: open
opened: 2026-12-25
priority: P1
cost: M
---


**The document.** An L, `(0,0) (2,0) (2,1) (1+s,1) (1+s,2) (0,2)`, its inner corner filleted at 0.2, extruded 1 m, its lower
half cut off by a slab. Driven at `s = 0 ± 1e-5`: none of 12 leaves certifies. Those read are `FlipCrossing` on
`GermJoinRead::Nearest`, Zero at the nominal, Positive or Negative beside it. A box that holds or touches `s = 0` fails the
subtract on the same reading, whose margin is `[-h, h]`, at every `h` tried from 1e-3 to 1e-6. (At ±1e-3 the drive runs out of memory
before it says so: `a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes`.)

**Who asks.** `boolean::join::first_pair` picks which of a round's germ pairs to commit first, by the difference of their
chords (`nearest_sign`). Here two pairs' chords differ by `s`.

**The answer builds nothing.** Where every germ is its nearest's nearest, `first_pair`'s doc argues that any order commits the
same pairs, so a tie or an in-band reading is free (`FreeOf::Band`). A sign that turns is still a choice on the record, and an enclosure
wider than the band still refuses. **No member is built otherwise**: at `s` = ±1e-3, ±5e-4, ±1e-5 and 0 the cut body has
the same faces, records, counts, vertex order and names.

**The cure.** Where the round is all mutual, do not ask: commit the first met in scan order. The two entries of one pair are
still held to one distance. Where the round is not all mutual the order matters, and stays asked and recorded. That row must
stay red-able: `a_tie_between_mutual_pairs_beside_a_non_mutual_germ_refuses`.

**What it moves.** At `f64` the first pair committed changes where the nearest was not the first met, so keys may move and the
matching may not. The doc also says that a later round can refuse under one order only. Both are to be counted.

**Done when** the document certifies at ±1e-5, and at ±1e-3 with the row above.

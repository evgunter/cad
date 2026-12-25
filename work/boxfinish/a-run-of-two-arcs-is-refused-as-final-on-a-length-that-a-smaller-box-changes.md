---
id: a-run-of-two-arcs-is-refused-as-final-on-a-length-that-a-smaller-box-changes
kind: issue
title: Whether two arcs share a run is refused as final where the length from below lies in the band, though that length grows on a smaller box
status: open
opened: 2026-12-25
priority: P2
cost: E
---

By reading, and not seen to happen. `geom_brep::curve_pair::arcs_run`
`run_of` reads a copy's length from below and from above, and where neither
answers it refuses on the first of the two that is undecided. The length from
below is a number in `T` less `Off::charge`, which goes to zero with the two
carriers' gap, so it can grow on a smaller box. Where its enclosure lies wholly
in the band, `Margin::of` and `Margin::less_reach` call that final, though the
length from above is past the band and a smaller leaf could read the first past
it too. ERROR-DESIGN E6 refuses as final only what no smaller leaf could
decide.

It costs certified mass, and no wrong answer. It is no case of
`geom_core::solved::at_both_ends`, whose two ends are of one value: the two
here are different numbers, at the least and the greatest speed over the
stretch.

**Done** when the refusal is final only where both lengths lie wholly in the
band on one side, or a row shows that no smaller leaf can decide it.

Found while the readings at both ends of a reach were given one reader.

---
id: a-strips-middle-decides-its-caps-height-times-the-bases-length-at-the-band
kind: issue
title: present_plane's strip middle decides the cap's height over the base times the base's length against the band, a rate times a length
status: closed
opened: 2026-12-13
priority: P2
cost: E
refs: [the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate, a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band]
closed: 2026-12-13
---


## Finding

From EMBED's `embed/widths-as-signs` (2026-12-13), on merging main
`c5f57c3545`. `crates/topo/src/injective.rs`, `present_plane`'s `along`
in a strip's middle (landed by `embedcorner/strip-middle`): the cap's
height over the base in the base's frame, `h`, times the base's length,
is read with `positive(h * len, SELF_INTERSECTION_CORNER)`, that is
`interval_sign_as` against the run's band. That is a rate multiplied by
a length and held against the band, which `[topology.tiers]` (Ev, PR
8533) rules out of the certificate: the unit above made the strip END's
cap (`capped`'s base lean, `leans_in`) and every other one-face lean of
`present_plane` a sign. The same unit measured that no buildable body
puts a face narrower than the band on these leans' path: of the five
candidates it built, each was refused first by a builder, by tier 3 or
by the door's distance.

## What would replace it

`h`'s sign alone (`enclosure_sign_as(h, SELF_INTERSECTION_CORNER)`, as
`leans_in` reads the base's lean), the cap's line strictly above the
base over the reach. Owed first: the strip-middle rows that pin this
threshold (a strip narrower than the band, read or not) re-stated on
what they would then read, and the populations that unit used, both
scalars, default ε and 1e-12.

## Closed

2026-12-13, no defect: the reading is a distance, not a lever
(EMBED's orchestrator's ruling on `embed/widths-as-signs`' fix pass, by
`[topology.tiers]`' two kinds). The finding above misread its units.
`capped` solves the cap's points in the frame `p + x·a + y·b`, `b` the
base's vector `a` turned a quarter toward the face, so `|b| = |a|` and
`h` is the cap's height over the base's line in units of `|a|`; times
`len = |a|` it is that height in metres, along the base's unit normal.
The cap does not meet the base over the reach, so `h·len` is a piece
clear of a separator, which the clause decides as a distance past the
band, as `positive(h * len, SELF_INTERSECTION_CORNER)` does. No rate is
multiplied by a length there. The strip end's cap reads its base's lean
the same way (`capped`, at the band, on that branch).

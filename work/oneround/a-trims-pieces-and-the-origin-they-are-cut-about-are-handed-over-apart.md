---
id: a-trims-pieces-and-the-origin-they-are-cut-about-are-handed-over-apart
kind: issue
title: Trim::from_pieces takes a trim's pieces and the origin they were cut about as two arguments nothing ties together
status: open
opened: 2026-12-18
priority: P3
cost: M
---

Found by PR 9012's review (style item 11); filed by its fix pass, which
narrowed it and left the rest.

`topo::spline_trim::Trim::from_pieces(pieces, domain, origin, periods, ..)`
takes pieces already cut about an origin (`bezier_pieces`,
`image_pieces`) and that origin again. Nothing ties the two, so a caller
can hand pieces cut about one point and name another, and every query is
then read against a trim moved by their difference.

Since the fix pass, production goes through one place:
`TrimChart::trim` hands `from_pieces` the chart's own start, the same
value `TrimChart::chain` cuts every image about, so the two production
callers (`Trim::of`, `ring_decks`) cannot disagree. The test rows still
call `from_pieces` directly with pieces and an origin of their own
(`spline_region_rows`' `FarSheet::trim`, the square-trim rows).

Owed: a type that owns the origin and mints the pieces (a chart's cutter
that returns pieces stamped with their origin, and a trim built only from
those), so the pairing is held by construction rather than by
`TrimChart::trim` being the only production caller.

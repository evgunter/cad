---
id: a-ray-is-read-clear-of-a-curved-edge-at-a-closest-approach-nothing-shows
kind: issue
title: A ray is read clear of a curved edge at a closest approach that nothing shows is one
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The finding

`solid_contain::curved_edges`'s `passes` carries a seed to the ray's closest
approach to an edge by alternating feet, `FEET` rounds of `Span::foot` and the
ray's own foot, and reads the point it ends at with `Span::read`. `Off` there
answers `Passes::Clear`: the ray passes clear of the edge.

That is true of the point. It is true of the ray only where the point is its
closest approach, and nothing shows that it is. A foot whose search admits
none is a seed (`geom::Foot::unsettled`), and the rounds go on from it as from
a foot, so the point they end at depends on whether feet were found. Over a
box or beside an oval's farthest point they can end elsewhere, off the edge,
where the ray passes within the band of it. Read clear, the edge marks no
graze.

Found by the review of PR 10502, by reading; no body is shown to misread. It
stood before that PR, which took the feet's admissions off the record and left
this reading as it was. The rays are attempts of the reader door, so the
admissions left no record before it either.

## What a fix owes

Clear from something that holds along the ray: the edge's whole span past the
band from the ray's near stretch, or the certificate of the pair's polish.
`work/onehome/a-ray-edge-closest-approach-is-a-second-spelling-of-the-pair-polish.md`
is the closest approach's own row, and a fix there may settle this one.

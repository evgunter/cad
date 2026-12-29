---
id: the-far-parts-reading-gives-up-on-some-sound-handles
kind: issue
title: The reading that a band keeps clear of itself gives up on some sound tilted handles, after about 20 s
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
cost: M
refs: [a-grown-bands-far-parts-are-not-read-against-each-other, a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup]
---

The growth of a closed edge reads its band's far parts against each other
where no proof covers the pair of supports, a ring and a cylinder among them
(`crates/geom-brep/src/growth/apart.rs`, PR 12163). The reading
stops at 60,000 cuts and then answers `Undecided`, so the fillet refuses.

Its author ran it on 21 random handles, each at 25, 60, 90 and 98 % of the size
at which a search in `f64` says that growth stops. It accepted 65 of 67
readings. Two leaning handles were refused, at 98 % and at 90 %, each after 17
to 23 s, and so was a short fat ring (a tube of 63 % of its radius) inside a bore, at
30 %, after 23 s. The search calls all three sound there. Upright and flat handles were all
accepted, and a plain mug (wall 40 mm, ring 25 and 5 mm) is read in 0.3 s at a ball
of 4 mm.

## Done when

The three are accepted, or the reading gives up in about the time that the
growth itself takes, and says that it could not tell.

## Settled

In PR 12163 the room before the fold is read to first order, with the bound of
each support's kind, and that was where the cuts went. The 21 handles at 25, 60,
90 and 98 % are all accepted wherever the growth itself gets there (67
readings), the two that leaned most among them. The most cuts that one took is
3,377. The fat ring inside the bore is accepted at 30 %, after 1,205.

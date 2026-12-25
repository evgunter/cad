---
id: a-curved-edges-two-passages-read-as-one-meeting-where-their-spread-straddles-the-band
kind: issue
title: a curved edge's two passages read as one meeting where their spread straddles the band
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P2
cost: M
pr: 10504
rides_with: a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge
---


## The finding

`curved_edges::fold` reads two passages of one curved edge as two
grazes only where their spread is decided past the band
(`== Ok(Positive)`). Anything else, a spread straddling Kε included, is
read as one meeting. The module's own doc says an edge met at two
places reads nothing there, so "one meeting" is claimed at members
where the code itself would set the ray aside. Found by both designers
on PR 9097; neither could prove the reading sound.

Masked on PR 8457's head: the kept escalation stops the leaf
certifying. It would be a wrong certified answer under any change that
drops an answering attempt's escalations (that PR's mutant M6).

## The fix

The band reading of
`a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge`:
within gives one meeting, past gives two grazes, a straddle sets the
ray aside. The row that shows it: a curved rim whose passage spread
straddles Kε over the leaf, comparing the leaf's answer with its
members'.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).

## Closed (2026-12-24, PR 10504)

As the fix says. The row that shows it reads `curved_edges::fold` itself
over a box and at its members
(`two_passages_across_the_bands_edge_are_no_one_meeting`): no body was
found that gives one edge two such passages.

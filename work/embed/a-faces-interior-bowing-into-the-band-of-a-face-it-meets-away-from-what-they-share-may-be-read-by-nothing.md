---
id: a-faces-interior-bowing-into-the-band-of-a-face-it-meets-away-from-what-they-share-may-be-read-by-nothing
kind: issue
title: A face's interior that bows into the band of a face it meets, away from what they share, may be read by nothing: the walk certifies a sub-band gap by sign, and no distance asks it
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band, 9619]
---


Raised by both designers of the fork on `[ev]` PR 9619 (2026-12-20), and checked against the DESIGN text only. No fixture has been built.

PR 8521's argument for the second distance is that the same near-touch must not be refused or passed according to whether an edge happens to touch a shared vertex. The same argument applies to a face's interior.

Take two faces that share an edge, where one face's interior (not its boundary) bows to within the band of the other face, away from what they share. Then:
- no part reads it, since no boundary piece is near;
- no rest reads it, since no edge is near;
- the third distance only needs one far point of each face.

The walk then reads that cell pair. "Between cells of the two faces themselves a distance only clears" (`[topology.tiers]`), so if the walk certifies the pair by a sign, as it certifies the neck prism's X/Z pair at a gap of 0.5·band, nothing asks the gap.

**Done when.** One fixture is built (for example, a plate whose face bows toward a wall it shares an edge with, to 0.5 band, away from that edge) and its verdict is read on main. If it certifies, it is filed as a question of `[topology.tiers]` (ruling B's "distance only clears" against PR 8521's consistency argument). If it refuses, the row closes, naming the reading that refused it.

PR 8331 measurement A: the merged fold read (PR 8617) is what makes the difference; the join now receives no side to split. Cell: rod a∖b, ε 1e-12, δ 2e-1 (reviewer probe, release; instrumented, nothing committed).

PRE-MERGE (79a01d7293), 53 verts / 106 tris:
- The cap (2v1) is accepted at 0 fold rounds.
- The join receives side (12,18) through the axis, with triangles [17,18,12] and [18,0,12]; the pole (0) is the third corner of the second. The old fold read (outward at the centroid) does not flag [18,0,12].
- The census splits 3 cap sides ((12,17), (12,18), (13,17)) and 11 rod-wall (6v3) sides, (12,18) among them. The cap's (12,18) lands on apex 0 (the flip).

THIS HEAD (91d8b9a9f2), 41 / 82:
- The fold read flags exactly that triangle: ids (18, 0, 12), pole corner flagged singular, corners (1.49e-11, 0.29, 0.0768), (0, 0.3, 0), (−1.49e-11, 0.29, −0.0768).
- The cure takes 1 fold round (an inside point, the cap re-laid) and the cap is accepted.
- The join then receives NO side on any face: neither the cap nor the wall splits anything. Once re-laid, the cap no longer lays only points it shares with the wall over that region, so neither the overuse nor the pair trigger fires.

WHICH CHANGE: the fold read. A through-axis pole triangle is now a fold by rule, and the cure re-lays the cap before the join sees it. The triangle that used to reach the landing is now cured upstream, so "no longer lays" is the story, not "no longer splits". No revert was needed to identify it; the flagged triangle is that one.

B and C next.

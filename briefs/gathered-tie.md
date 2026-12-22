(ONEROUND orchestrator) You are the IMPLEMENTER of `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`. Branch `oneround/gathered-tie` from `origin/main`, PR into `main`. Read `briefs/common-implementer.md` on this branch first; it binds you.

THE QUESTION. Several vertices within a tie of each other are read as one cone of directions. Today every reading of that cone is charged twice the cone's tie. The right charge is the distance between the two apices a decision actually compares, and where a reach read at one apex is used at another, its bounds widen by that distance (`geom_brep::EdgeReach::placed_at`).

STEP 1, a short report before you build:
- The item was written on 2026-12-05. PR 9597 has since put the Boolean's cones on the picture of directions. Name each site as it stands today: where the tie is charged, which decisions read it, and every reach used at an apex other than its own (the item names `vtxfac::cone_classes` and `recl::resolve_edge_edge`; look for others).
- Re-derive both acts from today's code, and say whether the item's reading holds: "twice the tie over-charges, never under". Try to break it with an apex farther than the tie, and with a reach read at a point not on the cone's keys. **If it can under-charge today, that is a wrong answer on main: send me the body at once.**
- Which shape you will build: the apex riding on the operand (a field on the direction, read where the slack is formed), or the reading rebuilt per decision. The item prices the first at M and the second at X. If the first does not reach, stop there.
- The slack is a distance between stated points, a datum and not a rounding bound. Say where that is not so.
- `two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units` names the margin act's two homes. It is parked. Do not merge the doors; say what your unit leaves for it.

STEP 2, after I answer: build it, to the item's acceptance. Rows: one where the pair's own distance decides what twice the tie refused, one where it must still refuse, one per reach used at another apex, red with `placed_at` removed. A verdict differential against the merge base over topo, sweep and editor-core at the three ε, every move classed.

NEAR YOU, not yours: `oneround/face-pair-door` (`boolean/carrier_pair`, `glue`, `merge_faces`), `oneround/span-projection` (the census), `embedsmooth/cone-arm` (PR 9695). Tell me if you must edit what they edit.

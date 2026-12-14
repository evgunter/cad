# Fork 12 — addendum 7: the rims chorded alike (M-f′)

As the implementer reports it at 21:03Z, word for word; the orchestrator has run none of it. The probe and its hacks are on `tesslane/lattice-node-out-probe` @ 120c58f7d3 (never merges); the chord hack for this run was uncommitted on top of it when this was sent.

> (lattice-node-out) 0 and M-f′. Your 20:46Z message (N-1 to N-4, M-g) has NOT reached me; please resend it.
> 
> 0. The probe and its hacks are pushed to `tesslane/lattice-node-out-probe` @ 120c58f7d3 (never merges). Its commit message lists the env toggles. M-f′'s chord hack is on top of it, uncommitted for now. `tesslane/lattice-node-out` is untouched (2ed66a9956).
> 
> M-f′, rims chorded alike. Measured. The hack (`LANE_RIMUNION`, in `chords::compute_chords` after the last loop): every edge that is a circle of radius 1 about y at y = ±h gets extra chord parameters at the other rim's chord azimuths. The extra points are minted on its own carrier. The cut lands in `ChordPass`, so both faces of each edge (the inner 1v7 and the outer 2v5) read the same chords. The lattice columns come from the one-division hack (`LANE_ONEDIV`), so they are the union.
> 
> Rim chord azimuths, r 0.1 c 0.85 (3-D azimuth atan2(z, x); both cells give the same 1(c) answer, since c only moves the brick's x face):
> - Bottom rim, y −0.1, edge 3v1, not cut by the brick, a full circle: before, 0, ±45, ±90, ±135, 180 (8 chords of 45° = 360/8). After, plus ±31.788, ±81.192, ±130.596 (14 chords).
> - Top rim, y +0.1, edge 7v5, cut where the brick's y = 0 face meets it at ±31.788°: before, ±31.788, ±81.192, ±130.596, 180 (6 chords of 49.404° = (360 − 2·31.788)/6). After, plus ±45, ±90, ±135 (12 chords).
> - Each rim is chorded uniformly over its own arc (spans 360° and 296.42°), each at its own count. So the two sets interleave: only 180° is common.
> 
> Results: r 0.1 and r 0.05 at c 0.8 and c 0.85; δ 1e9, 1 and 0.3; removal off and signed. That is 24 runs, and every one meshes and passes check_mesh. No face of any cell takes a fold, removal or correction round (the probe logs no face with a nonzero count). Triangle count is 226 in every run. No fold, so no first folded triangle.
> Prediction ("every cell meshes with removal off and no round"): confirmed on all 12 cells × 2.
> 
> For contrast, from M-f: before the cut, one division alone failed at r 0.1 c 0.85, and nothing meshed r 0.05 at either c.
> 
> Next: 1(a) columns from one rim only, 1(b) W/wide with the both-rims hack, 1(d) the outer face, unless you reorder.

## What happens next

Both designers' round 6 answers name this result (the body meshes with the rims cut alike and the removal off) as the case in which each holds the same final state: each rim's chords cut at the face's other rims' chord points along the same axis, the lattice through all of them, and the removal paragraph struck. Both also said Ev is not to be asked on this body alone. The implementer's next run is the count both asked for: the same cut over the ci set and the pole map with the removal off (faces with two or more rims along one chart axis whose chord points differ, by surface kind; chord points the cut adds after closure; outcomes, rounds and triangle counts before and after; rims that agree to a rounding but not bit for bit). Then the other arms with a rim along a chart axis. The single-rim runs are dropped unless one of you asks for them.

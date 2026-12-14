# Review: PR 9317 (embedchart/collinear-chain), frozen head 3763074a4a

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-chain-of-collinear-shared-line-edges-has-no-departure-separator-and-its-straight-corner-presents-as-two-pieces.md`. Read the PR body whole, including its contract note.

The change, in `crates/topo/src/injective.rs`:
- Part 1, `planes_through`: for chained collinear shared line rims, the separator is the plane through the first rim's line. A rim is listed exactly only where `one_stored_line` holds; any other is banded.
- Part 2, `present_plane`'s `straight`: two line edges on one stored line leave V in opposite directions.
  - Both shared: Zero::Side over both edges.
  - One shared: Zero::Past, read only through past_read's guard.
  - Vertex-alone, and slits/spikes (told apart by the far-ends dot sign): the Pair is kept.
- `one_stored_line` is decided from the lifts, never by an angle. The gate piece's `stated` is not read.
It couples EMBEDCORNER (present_plane is its code) and EMBEDGATE (Departure / cusp).

## A: soundness
- **`one_stored_line`:** directions one value, and (origin difference) × dir enclosing zero alone. Is this decided soundly at `Interval` for:
  - nearly-collinear lines, apart by an ulp;
  - lines one only after a turn (the keel residue);
  - the lifts' arcs following the least carrier, turned?
  Can two lines that are not one pass?
- **The slit/straight tell (the far-ends dot sign):** is it sound when an edge is very short, or its far end is near V? Can a spike (angle 0) read as straight (π), or vice versa?
- **Zero::Side over both edges, both shared:** is the side read right when the two faces' sides flip across V (a straight corner that is a fold)? Try to build a certified body that crosses. Start from the keel and from `two_straight_corners_meeting_past_their_shared_edge_are_never_parted`, and vary the pose (mirrored, turned, off-grid).
- **Part 1's separator:** with a chain of 3 or more rims, a rim that is banded rather than listed: is the plane still a separator? Construct one.
- **Mutants:** re-run at least the past_read guard and straightness-by-angle mutants. Name a guard no row distinguishes, and mutate it.

## B: contract, couplings, evidence
- **The contract note:** for every reader of `Zero::Side` / `Zero::Past` from `present_plane`, verify by inspection (file:line) that the new straight readings meet what it assumes. EMBEDCORNER's `unread_corners` / `beside_*`, EMBEDSMOOTH's separators, and EMBEDGATE's cusp.
- **Rewritten docs:** the ~7201 doc, and Zero::Past's doc.
- **The evidence:**
  - the census "no verdict moved" (31,961 / 3,752 / 69);
  - the tour clean;
  - the gate-merge table (topo 4→2, union_pinch 7→1);
  - the correction that the 27 Crosses are slits and keep the Pair (spot-check one keel stamp if the build fits).
  - Not run: sweep/editor-core and two revolved_notch rows. Is that acceptable, or should one be run?
- **Pins:** the re-pinned `a_two_line_corner_is_two_pieces_that_cover_its_sector`. Check its derivation from geometry.
- **Filed rows (4):** real, well-scoped and prioritised? Also check the claim that EMBEDCORNER's vacuous 180° row doesn't redden.
- **Tracker:** the original row's status, the log lines, the slow-set entry, lint.
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/collinear-chain-review-<a|b>`. Don't merge.

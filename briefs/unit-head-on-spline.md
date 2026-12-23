# Unit F: an edge leaving a spline or spindle face has its head read to its leave

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/head-on-any-carrier`, cut from `embed/near-region-singular-charts` (f31b5c223c, PR 9896). Row: `an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum` (`work/embed/`, on that branch), P1. **Design first:** write no code past a scratch probe before I answer.

## Why it matters now

The **rest ask** (branch `embed/rest-ask-wired`, not on main) reads each edge that meets what two faces share. Near the shared vertex the edge is a **head**: within the level (K·ε + ε) of the face. Past that it is a **rest**, and must stand more than the band from the face. A head that stops short leaves a rest that starts in the band, and a valid body is refused. On a spline face every head stops short, because its surface stratum answers no. With the ask on, valid bodies that hold today refuse: the pinned corner's wall (`a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64`), perhaps the elbow's pinched wall (`pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall…`), and the tour's `twisted_loft`. `lily_leaf_a` ends in `BandGap`, not traced.

## What to read

- The tracker row on `embed/rest-ask-wired`: `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`, "Wired", causes 2, 5 and 6.
- `within_band_from`, `within_by_surface` and the edge stratum in `crates/topo/src/clearance/part_distance.rs`; `farthest_from_carrier`.
- `near_region_lifted`, `cuts_in_one_piece` and `placement_band` in `crates/topo/src/cell_region.rs`, with the argument at each.
- `[topology.tiers]` in `docs/DESIGN.md`.
- How a spline's foot is found and enclosed today: `closest_point`, `foot_within`, and what bounds the distance from above.

## What the design has to answer

1. **What shows a piece within the level of the FACE.** Two facts are needed: the piece is within the level of some point set of the carrier, and that set lies in the face.
2. My reading, to check and not to take: today's proof takes every carrier point within a reach of the piece, so it needs that set to be connected, and so a curvature reach for each kind of carrier, which a spline does not have at hand. A **path of the chart** beside the piece may do instead: any path is connected on every carrier, the distance from the piece to its own point of the path bounds the distance to the carrier from above, and the path is in the face if it is clear of the trim and one point of it is. No reach, no curvature, no list of kinds. If that holds, say whether it should replace the present reading on every carrier, and whether an edge leaving a cone from its apex (`an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach`) comes with it.
3. The lane on `embed/rest-feet-run` is building a run of a rest's feet placed by one station: connected pieces, each sharing a foot with the next. Your path and its feet must not become two of one thing. Ask it (session_018u3gVG4dtNxhJcxhCHSmmG) for its shape, in one message, and say which part the two share.
4. **Ways to a head that runs too far**, and what stops each. That is a silent wrong verdict: a rest that is in the band is never asked. Name at least: a path that leaves the chart's domain; a crease; a collapsed side; a seam; a foot on the wrong sheet; the trim read at the band.
5. **Cost**, for a head on a spline: how many evaluations a piece.

## The probe worth writing first

By closed form or a dense sample, where does the edge truly leave the level on the pinned corner's wall and on `twisted_loft`, and where does its head stop? If the head already reaches the leave on one of them, that body's cause is another: say what.

**Marker:** `HEAD ON ANY CARRIER DESIGN`, at most 25 lines, then hold for my answer. Tier: dual, letter H, logged by me in the row when the design is settled.

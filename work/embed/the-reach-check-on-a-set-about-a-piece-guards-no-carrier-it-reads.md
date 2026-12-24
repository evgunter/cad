---
id: the-reach-check-on-a-set-about-a-piece-guards-no-carrier-it-reads
kind: issue
title: The quarter-reach check on a set about a piece guards no carrier it reads, and leaves some sets undecided
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P3
cost: E
---


Found by the fix pass of PR 9896, extending its review's argument for a ring torus.

**What happens.** `cuts_in_one_piece` (`crates/topo/src/cell_region.rs`) reads a set about a piece on a plane, a cylinder, a sphere or a ring torus only where the set's reach is under a quarter of the carrier's (`one_disc_radius`). It asks this so that each ball about the piece cuts the carrier in one piece. Every ball does so on all four:

- Each piece of a cut holds a local minimum of the distance from the ball's centre, so it is enough that the only local minimum is the least distance, taken on a connected set.
- **A cylinder.** At azimuth `θ` from the centre's, the squared distance is `ρ² + r² − 2ρr cos θ + z²`. It grows with `|θ|` and with `|z|`, so its one minimum is the nearest point, or a circle where the centre is on the axis.
- **A ring torus.** The distance grows with `|θ|` at every tube angle, since the torus stays off its axis. In the centre's own half-plane the tube is a circle, whose one minimum is its nearest point, or the whole circle about its centre.
- **A plane and a sphere** are the same in fewer words.

So the check leaves sets undecided that are in one piece: `Near` at a thin ring's inner equator (`R − r = 1e-3`) at a reach of 3e-4. It is safe, and it costs a reading per set.

**What is still needed.** A spindle sheet, a spline and a fitted surface must stay unread, which today is `one_disc_radius` answering `None`. `one_disc_radius` has a second reader, in `crates/topo/src/clearance/part_distance.rs`, which is not covered by this argument.

**Where a spline face comes to be read**, its station is placed by its chart point (`chart_clearance`, `crates/topo/src/cell_region.rs`), so it speaks for its own sheet of the chart alone. Whatever gives such a carrier a reach has then to show the set connected in the chart, and not only in space: two sheets that pass within the reach are one set in space and two in the chart.

**What would mend it.** Answer by the carrier's kind: true on the four, the apex plane on a cone, false elsewhere.

**Mended** (`embed/rest-ask-wired`, 2026-12-23): answered by the carrier's
kind, as above, on a carrier whose reach is read above zero. It costs a valid
body once the rests are asked: `by_feet` asks for a ball of the band's radius,
which on a tube 1.15 bands thick is never under a quarter of it, so
`the_walk_cuts_where_its_cells_read::a_bore_a_band_or_two_wide_is_embedded`
was refused.

`one_disc_radius` is gone. Its readers, each of which may now hold a set wider
than a quarter of the reach:
- **`near_is_free`**: the set is the union of its piece's cuts. Each is one
  piece and not empty, and they are closed and follow the piece, so the union
  is connected. It meets no stop, so it lies in one part of the carrier less
  the trim, though it go round the tube.
- **`by_feet`** (`one_side_at_the_band`): the carrier points within the band
  of a point of the part. None is a point of the trim, which is past the band
  from the part, and they are one piece, so the foot's side is theirs.
- **The head's path** (`path_on_face`) never asked it: a path is connected as
  the image of a segment.
- **A row's stand-in door** in `part_distance.rs` used it as a width to call
  clear, and now has that width written out.

Row: `cell_region::margin_rows::a_ball_wider_than_the_carriers_radius_cuts_it_in_one_piece`,
which also counts the pieces of each cut on a grid of the carrier.

## Merged from `the-placement-readings-reach-term-has-no-row-that-reads-it` (2026-12-24)

The mutant that reads the reach as infinite (every carrier cut in one piece)
survives on a ring torus, and is red on the cone alone
(`feet_rows::parts_beside_a_cone_and_across_a_pole_are_placed`). The argument
above is why no torus fixture exists, so answering by kind settles both. The
cone's row has to stay red under the same mutant.

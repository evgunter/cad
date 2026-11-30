- **A verdict's lever arm** (`Lever<T>`, the arm of
  `Margin::levered`). It is the length at which a tilt (a sine, a
  cosine, an angle between directions) displaces the geometry it
  governs, and a reading is levered only where that displacement is
  what is held against the tolerance. It is built only from its
  sources: a read of the
  consumed extent, a curvature arm `1/κ_rel`, or the session box where
  no geometry is in hand. The read runs one way: a length that places
  or sizes geometry is a read of that geometry, not of a lever. Rates
  are not levers: they go through
  `levered_inv` and the metric doors. A length that is the reading
  itself (a residual, an offset, a stand-off) is the margin, and a
  tolerance is the band's: neither is an arm. A dimensionless factor
  belongs to the reading, not the arm. The point-level reads (two
  points' distance, a point set's reach from a pivot) live beside
  `Lever` in `geom-core`; covers and `Reach` stay in `geom_brep`. A
  lever is never shorter than the region its verdict governs and no
  longer than the site's own measure of it: a lever read off a
  consumed extent is known from both sides, each measured from the
  site its datum is read at: from below off points known to lie on the
  region and from above off its cover. A verdict is served only where
  it holds at every length between the two: for a reading multiplied by
  its lever, a definite sign at the bound from below and a Zero at the
  bound from above. Where the two disagree the reading is in band and
  is refused as one.
- **The consumed extent** (`geom_brep::Reach`): the region a verdict
  is used over. It is one type, built only from the geometry consumed
  (an edge over its span, a face's region, two faces' meet, a bounded
  carrier, each read as its cover), never from a length a caller
  vouches for. `ExtentBall` is its ball payload. A reach holds its
  region as a cover and no carrier. Where a verdict reads its datum is
  derived from the extent, never chosen: a datum fixed by a carrier's
  form (an apex, a centre) is read there, and a datum free along an
  axis is read at the middle of the extent's window along it. Its
  lever is the extent's far distance from the site its datum is read
  at; the least over all sites is not owed. A tilt moves a point of
  the extent by the tilt times that point's distance from the line it
  turns about, which is never more than its distance from any point of
  that line. So a lever read from a point proves a Zero, and a
  definite sign of a datum that turns about a known line is levered
  from that line: a dihedral along a line edge, from the edge's line.
  A verdict on the turn between two directions
  out of one point, each with its own extent, when used over the part
  where both run, is levered at the lesser of the two extents' far
  distances from that point, each read from below and from above. A
  verdict used over more or less reads the extent it is used over. A
  direction drawn between them has no extent of its own, and a verdict
  on it reads the extent it is used over: that same part, or the face
  the direction lies in. That site is the origin of a tilt bound,
  not a claim about the entity: any site is sound provided the datum
  and its lever are read at the same one, so a record whose verdicts
  all read from one site over one extent may hold that extent's lever,
  read from below and from above, and a record whose verdicts read from
  different sites, or are used over different extents, holds its
  region, not a lever.
- **The session box** is one predicate over the region a piece of
  geometry occupies, never a carrier's stored terms. The region is read

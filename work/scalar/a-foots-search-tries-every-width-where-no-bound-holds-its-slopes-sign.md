---
id: a-foots-search-tries-every-width-where-no-bound-holds-its-slopes-sign
kind: issue
title: A foot's search still tries every width where no bound holds its residual's slope to one sign, and at a held end with no root beside it
status: open
opened: 2027-01-02
priority: P3
cost: M
---

**The gap.** `proved` (`crates/geom/src/curves/one_foot.rs`) passes over the widths that the
residual's slope rules out only where `one_root` proves that slope one sign across the bracket.
Elsewhere it tries up to 48 widths from one unit up, and over a box each failing try climbs the
symbolic ladder.

- **A spline or a spiric is given no bound at all** (`carrier_speed::closed_rates_hi`), so it always
  goes width by width.
- **About a centre of curvature** the slope has no one sign to prove. Every width is owed there.
- **A held end whose sign is decided, with no root beside it inside the hold.** In the one looked at,
  in `geom-brep`, the plain intervals decided every try.

**What a spline would need.** The bounds that it has (`accel_upper_bound_over`) were tried in PR 11952
and taken out, for two reasons that its third review measured:

- They read a table of every span, and `session_memo` holds nothing inside a symbolic session. Four
  feet on a cubic of 64 spans went from 41 ms to 2,560 ms. So the bounds have to be of the spans
  under the bracket alone, or be held for the session.
- Past a clamped spline's end they answer its end span's own bound, which does not hold for the curve
  extended there, and a search held to no interval can reach there. Another foot was given 3 times and
  a foot refused 4 times in 120,000. So there must be no bound past an end.

A third derivative's bound is needed with them, which no spline has, and a corner at a knot must
void all of them.

No sketch or body with a spline was timed where this costs: the ellipse arcs that the drive was slow
on are conics, which have the bounds.

**Done when** a spline has such bounds, or a drive over a box of a sketch with a spline arc is timed
and the time is not here.

---
id: a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads
kind: issue
title: a clamped view of a periodic loop whose end lies one to three ulps from a knot inside it holds a span that narrow, which the certificate's tube limb can refuse
status: open
opened: 2026-11-17
priority: P2
cost: E
design: true
---


Found by the periodic-loop carrier unit
(`a-quadric-pairs-section-spline-carries-a-c0-knot-the-chord-pass-refuses`,
branch `sectarms/periodic-loop-carrier`), which was asked to handle a
clamped view that starts within rounding of a knot and say what it did.
It did nothing: the view is cut by exact knot insertion, and this row is
what that leaves. (The view is the loop's restriction only in the base
turn; past `u₀ + T` it stands on knots `fl(u_i + T)` and is the loop to
that rounding, `geom::curves::periodic_nurbs`' module docs.)

## What

`geom::PeriodicNurbs3::clamped_view` cuts the span `[a, b]` out of the
loop by knot insertion at `a` and `b` (`NurbsCurve3::split_at`). Where
`a` lies a few ulps *under* a knot `u` of the loop, `u` is the view's
first interior knot and the first span is `u − a` wide. The insertion is
exact and the view is a valid clamped cubic with simple interior knots,
but that span's four control points differ by less than their own
rounding, so nothing read off their differences (a derivative hull, a
box orientation) means anything. The same holds at the view's end for a
knot a few ulps under `b`. An end exactly on a knot, or a few ulps past
one that then lies outside the view, has no such span.

## Measured

`geom_brep::certify_rung3` (the edge door's limbs) on the clamped view
of a whole seated turn, the seat `k` ulps under a knot, on three
cylinder × sphere poses (wall radius 0.5; ball `(d, R)` = `(0.5, 0.3)`,
`(0.2, 0.699)`, `(0.1, 0.7)`), four loops, three knots each (the 4th,
41st and 121st), at the witness band:

| `k` ulps under the knot | seats | certify | refuse `TubeProbeSilent { rungs: 20, refused: 20 }` |
|---|---|---|---|
| 0 (on the knot) | 12 | 12 | 0 |
| 1 | 12 | 8 | 4 |
| 2 | 12 | 11 | 1 |
| 3 | 12 | 11 | 1 |
| 4, 6, 8, 12, 16, 32, 64, 256, 4096, 2²⁰ | 120 | 120 | 0 |

So a first span of one to three ulps refuses limb 3 on some loops, and
one of four or more never did. The refusal is loud and typed; no wrong
answer was seen. A seat `1e-15` over the base knot (a last span about
4.5 ulps wide) certified on every pose.

## Where it can arise

An edge's span ends are foot parameters read on the loop
(`CarriedComponent::place`, `PairSection::seat`). A foot within three
ulps under a knot is a coincidence of measure about `1e-13` per site per
loop, except by construction: a site that is one of the march's own
samples (every knot of the loop is one) reads a foot within rounding of
that knot, on either side.

## The fork

Three ways to keep such a view readable, none of which the ratified text
picks:

1. **Cut the view at the knot** where its end is within a few roundings
   of it, and restate the end knot as the end asked. Built and measured
   on this branch (eight roundings: every seat above certified) and
   taken out: it names the unit roundoff outside `geom-core`, which
   `[simple.conditioned]` and `scripts/gates/bare-rounding-allowlist.sh`
   refuse, and the view is then not the loop's restriction.
2. **Decide the end at the knot** within the band (a `k_stats` reading:
   Zero cuts at the knot, a decided gap inserts, a gap in the band
   escalates). That is the near-start refusal PR 7042 removed, at every
   knot of the loop: at ε = 1e-6 a loop of 265 knots refuses about one
   site in two hundred.
3. **Read the foot at the knot** where the knot's point is itself within
   the zero of the site: both parameters are then witnesses of the site
   (`CarriedComponent::reads`' "the reading's witness"), so the choice
   refuses nothing. It moves a parameter by up to the band over the
   speed, and is a new decision site in `pair_section`.

Until one is picked the view keeps the exact insertion, and a span that
narrow refuses at the edge door.

## Added at PR 7052's review

- **One case of this is fixed, exactly.** A view cut whole turns away
  restates its interior knots by `+kT`; a knot whose restated value *is*
  the view's own end is that end, and the view is cut at the knot
  (`clamped_view`, by exact equality, no tolerance). Before that a whole
  turn from a knot's second-turn copy had no view on about 45% of knots.
  What is left is the end a few ulps from a knot and not equal to it.
- **A fourth route, inside `[simple.conditioned]`**: form the view's
  derivative net by knot insertion into the *parent's* derivative net,
  rather than as differences of nearly coincident view control points.
  The narrow span's derivative is then well-conditioned and no end is
  moved.
- **Route 1's objection is narrower than this row first said.** It
  names the unit roundoff outside `geom-core`; a primitive inside
  `geom-core`'s spline module is not ruled out by that gate.
- **Priority.** "Where it can arise" above says a site that is one of
  the march's own samples reads a foot within rounding of a knot. That
  is by construction, not measure zero, so this is P2.

`geom::curves::periodic_nurbs::tests::a_view_beside_a_knot_keeps_the_exact_insertion`
pins the insertion; `geom-brep`'s `pair_section::a_seated_loop_has_no_start`
pins that seats an ulp to each side of a knot read a simple-knotted view
of the loop.

## 2026-12-23: from SECT, the fourth route recommended (PR 10000)

Ev approved that an edge cut from a proved curve rests on that curve's
proof (O5), and asked of this refusal: "if it's not a
running-out-of-budget thing, does it mean the method used there is not as
strong as it could be?" It does. Every rung reads the one sliver span,
whose direction is a difference of nearly coincident controls, so no
rung answers and more work would not help.

Once the build lands
(`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`),
a chord cut from a marched loop no longer meets this. What still proves
an edge over its own span does: a moved body and an import.

SECT recommends the fourth route above. It moves no end and names no
rounding, and the direction it reads is the loop's own, which is well
conditioned. It is not measured yet: the seats of the table are the test.

## 2026-12-26: what a ring's own start does today (SPLINEWALL)

**The fork is open, and nothing here picks a route.** This is the means in use
at one knot until it is picked.

A plane's section round a closed spline wall is a loop whose base knot is
where it crosses the wall's seam. A wall of one face has its edge there, so
every such cut puts a vertex on that knot, and its foot reads a rounding to
one side of it. Two things failed on it: the edge's image on the wall had no
solution (its nodes stood a rounding apart), and the piece's mesh asked for
2·10⁸ chords (`ResolutionOverflow`) off the narrow span's second derivative.

Today, on every fitted loop, a site within the band's zero of the point of the
loop's own start reads the start (`CarriedComponent::at_its_start`, the third
route at that one knot). It measures the site's own distance, so either
parameter witnesses the site, and it is a pick off the record (F66). An image's
nodes leave out a knot within a rounding of the span's end (`carrier_image`'s
`chain`). The fourth route would make the first needless.

**Another knot is met by construction too.** A loop's placement starts from
breaks at eighths of its length, so a wall parted at half a turn has its second
edge on the loop's middle knot. Driven at ε 1e-9: `round_barrel(false)` parted
at (0, 0.5), less the half space above `z = 0.5`, builds, and its mesh refuses
`ResolutionOverflow { count: 22856645.0 }`. At 1.37e-12 it meshes, and so do
the cut at `z = 0.3` and the straight wall at both ε. That the narrow span is
the cause is likely and not traced.

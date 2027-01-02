---
id: a-corner-at-a-short-spline-edge-between-nearly-level-faces-refuses
kind: issue
title: A cut corner at a spline edge too short for its two faces to tell its direction is read by its fitted slope, which nothing bounds
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found 2026-12-26 by the battery of `analysis/splitdoor/corner-directions/`
(PR 11586). The id is from when such a corner refused; it now builds, on the
slope.

A spline edge's direction at a corner is read off its two faces
(`topo::star::ground::edge_direction`), as `crates/topo/src/link/README.md` asks
("One home, and every reader reads it"). Over its extent `L` two planes `θ`
apart part by `L·sin θ`, and an edge where that is not past the band is too short
for them to tell (`Unsaid::Short`): up to about `Kε/sin θ` long, a micrometre at
0.01 rad and ε 1e-9, a millimetre at ε 1e-6. So is one no longer than its ends
stand off its faces, and one that leaves a point where its faces are tangent, up
to about `√(2Kε/λ)` long, `λ` the lesser extreme of the difference of their
second forms.

There the corners of the Boolean and the splitter, the fate cut among them,
take the spline's own slope as if it were exact
(`star::Departure::of_a_cut`). Its certificate bounds how far the spline stands
off its faces and not its slope. **No body is known to come out wrong by it**:
every cut of the battery's hooked short edges that builds has the closed form's
volume, up to 42° off the line, the same as on main. Refusing instead refused 232
of the 1,448 cuts that main (8cdb4a699) built there. Tier 3′ in the census refuses such an
edge (`CurvedUnread::EdgeDirection`).

The rows that hold the builds are
`splitting::fitted_corner_rows::a_split_that_leaves_a_short_spline_edge_builds`
and `boolean::fitted_corner_rows::a_corner_of_a_short_spline_edge_builds`.

## What a fix takes

A direction with a bound, in place of the slope: the chord between the edge's
two ends. Where two planes part by nothing past the band over `L`, every line
between two points on both is on both within it, whatever way the spline sets
off. Its error is made of how far the ends stand off the two faces, and of how
far the edge can bend over its length. It is charged as the faces' own is
(`EdgeReach::drifting`).

That is a reading by places, as `census::curved::runs_ahead` is in PR 11375.
That reader does not give it already: it says which of two ways a run goes along
an edge, by the order of two places' parameters, and gives no direction and no
error.

The readers that stand beside the inside of an edge (`ground::course`), and the
closed seam in `zip`, still refuse or leave it undecided there. The same
direction would serve them.

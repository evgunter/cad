---
id: a-corner-at-a-short-spline-edge-between-nearly-level-faces-refuses
kind: issue
title: A corner at a short spline edge between two faces at a small angle refuses, where its fitted slope built it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found 2026-12-26 by a battery on `corner-directions` (PR 11586).

A spline edge's direction at a corner is read off its two faces
(`topo::star::ground::edge_direction`). Over its extent `L` two planes `θ` apart
part by `L·sin θ`. Where that is not past the band, the edge has no direction,
and the Boolean and the splitter refuse its corner (`EdgeDirectionUnread`). So an
edge up to `Kε/sin θ` long is refused: a micrometre at 0.01 rad and ε 1e-9, a
millimetre at ε 1e-6. A split that would leave such a stretch beside a vertex
refuses too. The rows are
`splitting::fitted_corner_rows::a_split_that_leaves_an_edge_with_no_direction_refuses`
and `boolean::fitted_corner_rows::a_corner_of_an_edge_with_no_direction_refuses`.

**The fitted slope built all of these, with the right volumes.** Of 1,600 cuts
through an end of a short straight or hooked spline, main builds 1,448, and
232 of those refuse here, the same at ε 1e-6, 1e-9 and 1.37e-12. All 232 are at
edges between planes 0.01 rad apart (15 to 1,000 ε long) or 0.1 rad apart (20 to
100 ε). None at 0.6 rad or more is lost. A line edge is read by its chord, and
builds.

The same rule refuses an edge between two faces tangent at its end, up to about
`√(2Kε/λ)` long, `λ` the smaller extreme of the difference of their second
forms. No body with such a corner was built: the Boolean of two cylinders
tangent at a point refuses.

## What a fix takes

A direction for the edge that the faces' certificate supports. A candidate is
the chord between its ends: where two planes part by nothing past the band over
`L`, every line between two points on both is on both within it, whatever way
the spline sets off. It needs a bound on its error, and an answer for the strip
where the planes' parting is in the band. The rule is `census*`'s own as much as
the corners' (`crates/topo/src/link/README.md`), so it is CENSUSREAD's to agree.
**Stacked on #11070.**

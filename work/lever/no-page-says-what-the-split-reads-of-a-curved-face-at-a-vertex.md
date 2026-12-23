---
id: no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex
kind: issue
title: No page says over which extent the split reads a curved face at a vertex, or what the wall's tangency there claims
status: closed
closed: 2026-12-23
opened: 2026-12-23
priority: P1
cost: M
---


## The question

The split cuts a body by a plane. At a vertex on the plane its rule (a)
(`topo::splitting::rules::apply_rule_a`) asks how each face there stands to
the plane. For a plane face, PR 9598 made the answer a claim over the face:
`AllZero` or `SomeNonzero`. For a curved face it still compares the plane
with the wall's tangent plane at that vertex, so what it decides is about
the tangent plane and not the wall. Nothing says over which extent that
reading is used, nor what a wall that is tangent there claims.

To settle: what the split needs to know of a curved face at a vertex on the
plane, over which extent, and which claim each of its readers acts on (rule
(a)'s tangent contact and its bend reading, rule (b)'s side, the cone's
apex, the join's pairing). The code's side of it is in
`parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`,
which waits on this.

## Found while weighing it (2026-12-23), for the unit that builds the answer

Read in PR 7948's branch, not run:

- **Two whole-face acts can give one entry two sides, and the last sector
  wins.** `apply_rule_a`'s docs call it reachable only through adjacent
  coplanar faces, "deterministic last-wins, as the book". A disagreement
  between two definite claims is evidence of a wrong reading, so it owes a
  refusal rather than a pick.
- `apply_rule_a`'s `unreachable!` on a wall's bend says `sector_face`
  admits only planes, cylinders and cones. It is `split_star`'s gate that
  keeps the other kinds out; `sector_face` admits them.
- `chord_join`'s `wall_section` levers a face-level pose from whichever
  vertex its caller hands it, so one face and plane can be read from
  different bases.

## With Ev (2026-12-23)

`[ev]` PR 9905, decisions 1 and 3, on `lever/ev-one-sided`. The two
designers agree. For the unit that builds it:

- The knife edge calls the door that check 4's meter gets
  (`restfront/check4-meter`), as `edge_wedge` should.
- `AllOnSide` has a second proof on a carrier that lies on one side of its
  tangent planes: the tilt at the vertex times the cover's far distance,
  plus the vertex's own offsets from the plane and from the carrier. It
  serves a wall trimmed by a spline edge.
- Count before landing, at ε 1e-6, 1e-9 and 1e-12: bodies that reach the
  retired default, and hole and pit poses whose knife edge moves.
- Neither traced a curved face lying in the plane through `finish.rs`.

**2026-12-23, Ev on decision 3:** "aren't knife edges generally allowed?"
They are (tier 3, C7, PR 5395), so the text was corrected: the cut leaves
the knife edge, and refuses a tangency only as unbuilt. The unit gives the
refusal that meaning (`KnifeEdge` today says no input declared it, which
tier 3 has not asked for since PR 3362). Building it is
`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`'s.

**Closed 2026-12-23.** PR 9905 merged into `oneround/ev-definite-sign`: decision 3 approved as corrected ("sounds good!"); built by `parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`.

# The problem

A loft's wall is a spline surface. Cut a loft in two with a plane and unite the
two halves: every pose refuses (a barrel, a round and a twisted loft, cut
across, along, or by a notch; both operand orders; ε 1e-6). The same with a
box or a cylinder builds. Cutting a body and joining it again is an ordinary
thing to do, so this is P0.

What is to be decided: **what the kernel holds to be true of two faces that
lie on the same spline surface, how it comes to know that, and what the
readers that meet such a pair do with it**: the boolean's crossing, sector and
join stages, the merge, and the tier 3 check that no two mergeable faces are
left. The pair above is one case. Another is on file: a degree-1 loft through
three or more translated sections has slab walls that lie on one plane, each a
separate spline face, and nothing merges them. A third is two lofts, built
apart, that meet on one wall.

## What was measured, by one lane, on main 2026-12-23

- Cutting keeps each wall face's whole original surface, so both halves'
  faces on one wall carry the same net, and the trims differ.
- The union stops in several places, one behind the other:
  1. an edge of one half that bounds a wall is walked against the other half's
     whole untrimmed surface. It lies in that surface along its whole length,
     so the walk reaches its floor and refuses;
  2. the cut edge against its own copy, stored as the same net run backwards;
  3. the cut edge, a spline, against the plane of the other half's cap;
  4. at the cut's corners, a wall of one half against the same wall of the
     other: they agree to every order, so no bend tells them apart, and the
     sector reading escalates. The lane has read the code for this one and
     has not traced the exact call.
  Stops 2 and 3 have local fixes that rest on nothing decided here. 4 was
  seen with 1 skipped by a patch that is not sound.
- Two faces on one analytic surface pass all of these: a ladder decides from
  the two surfaces' values, by margins, that they are one, and the stages
  skip or glue on that. It has no reading for a spline.

## What the texts say

They pull apart, and each has its history:

- `docs/DESIGN.md`: `[verdicts]` ("A coincidence is a margined verdict. Zero
  glues"), `[intent.geometry]`, `[topology]` (maximal faces). No exception for
  a spline is written there.
- `crates/topo/README.md`, "What else tier 3 asks": "Two splines are never
  decided equal from their values." It comes from the `[ev]` PR 7891
  (2026-11-30): its body carries it as a caveat within ruling 1, listed as a
  sub-question; Ev's answer was "1 and 2 sound good".
- `work/coincide/the-carrier-ladder-cannot-read-a-spline-carrier-so-coincident-spline-faces-never-merge.md`,
  from `[ev]` PR 5913 (2026-10-28), where Ev asked how coincident spline walls
  differ from the coplanar faces that the kernel does merge.

## Where to look

`crates/topo/src/boolean/` (the carrier ladder is `crates/geom-brep/src/carrier_eq.rs`,
`plane_eq.rs`; `reduce.rs`, `vtxfac.rs`, `join.rs`),
`crates/topo/src/splitting/`, tier 3 in `crates/topo/src/validate.rs`,
`crates/geom-brep/src/curve_pair/`, `crates/geom-brep/src/ssi/`,
`crates/topo/README.md`, `crates/geom-brep/README.md`,
`crates/sweep/tests/degree1_loft_slabs.rs`, and the tracker under
`work/coincide`, `work/splice`, `work/sectarms`.

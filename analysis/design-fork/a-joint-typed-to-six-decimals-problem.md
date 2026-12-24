# A joint whose two walls part by less than the band, and are not parallel

Handed to every designer, 2026-12-24, by the RESTFRONT orchestrator. Read
`docs/prompts/designer.md` in full first. It binds you. Below are the
facts and what needs deciding. The options are yours to find. My own
reading of the facts may be wrong, so check it against the tree.

## What needs deciding

Two walls meet along an edge. Their tangent planes stand at an angle of
1e-6 to 1e-5 rad, too large for the edge to be certified as a tangency. Yet
the walls part by less than the band before they run back together or end.
Main builds such a body and calls the edge a crease. PR 10099 (held, not
merged) reads it as no crease, and refuses the body. What should the
kernel hold about such an edge, and what should become of the body?

## Why it has come up

PR 9727 (Ev, 2026-12-22: "these both seem good, but it seems like maybe
there are principles that shouldn't be principles? like, these both seem to
follow directly from 'geometry has to be correct to within epsilon', more
or less") approved that tier 3 calls an edge a crease only where the two
faces part by more than the band, to second order, over the narrower
face's run:

  m = max over 0 <= s <= R of (sin θ·s − ½|κ_rel|·s²).

Its body says that a range of angles would then refuse at every
description, argues that this is right, and says that which operations
build such edges is not known. It asked for a census. PR 10099 is the
implementation. These came out of it.

**1. Sketches typed to a few decimals** (LEVER, comment of 10:54Z on PR
10099; probe on `origin/lever/typed-tangent-scan`). A line into an arc
that it is drawn tangent to, two lines home, corners rounded to so many
decimals (metres), extruded 0.5; lines 0.05, 0.2, 1; radii 0.02 to 5;
sweeps 0.3 to 1.2; four rotations; ε = 1e-9. Bodies that build:

| decimals | valid profiles | main 2f52809662 | PR 10099 at 753d8243a0 |
|---|---|---|---|
| 4 | 140 | 140 | 93 |
| 5 | 147 | 147 | 0 |
| 6 | 169 | 168 | 0 |
| 7 | 125 | 123 | 1 |
| 8 | 45 | 23 | 21 |
| 9 | 177 | 123 | 121 |

Every new refusal is `SliverJoin`. Main itself refuses about a third at 8
and 9 decimals; nobody has said why.

**2. A cut far from the edge** (LEVER, 11:01Z; row
`a_corners_strip_cut_down_refuses_at_rest` in
`crates/topo/tests/line_hinge_review_b.rs` on
`origin/lever/line-hinge-review-b`). A strip 1 wide, turned 5e-7 rad off
the wall beside it, is a crease. `split` or `subtract` cuts it down to
1.9e-3 wide or less. Tier 3 then reads the untouched edge over the
narrower face, finds no crease, and refuses the body.

**3. An older case of the same family**, on main:
`work/lathe/a-smooth-joint-whose-walls-part-in-band-refuses-sliver-join.md`.

## Where to look

- The meter: `crates/geom-brep/src/face_parting.rs` on
  `origin/restfront/check4-meter` (PR 10099's body and all its comments).
- What a smooth join stores: `must_carry_over_edge`,
  `must_carry_description`, `SmoothJoin`, `reask_pair` in
  `crates/geom-brep/src/dihedral.rs`; `topo/src/edge_wedge.rs`
  (`edge_wedge_description`, `sliver_of`); `sweep/src/swept.rs`
  (`rest_by_wedge`); tier 3's checks 2 and 4 in `topo/src/validate*`.
- The certifier: how an `Intersection`, a `TangentIntersection` and a
  conventional (on-pair or chart) description are each certified, and who
  reads a stored description afterwards and what they rely on.
- Ratified text: `docs/DESIGN.md` `[tolerance.epsilon]`,
  `[tolerance.residuals]`, `[edges]`, `[geom-brep]`; the README pages of
  geom-core, geom-brep and topo; PR 9727's body and Ev's comment in full.
- PR 10486 (LEVER) moves the same meter into the doors that write an edge.

## Bounds on the work

Write no kernel code for landing. Probes are welcome where a claim needs
one, in your own worktree, uncommitted or on a local branch. Run any
cargo command under `/home/user/cad/local-scripts/with-build-slot.sh --`,
narrowly (one package, one test), as the machine is shared and has about
20 GB of disk free. Put a target directory of your own under your
worktree and delete it when done. Push nothing and post nothing on GitHub.
Do not read branches under `analysis/`, other designers' reports, or
comments on PR 10099 dated after 2026-12-24T15:00Z.

Your report is your final message, 150 lines at most.

---
id: ssi-r3-slab-is-not-geometry
kind: issue
title: ssi: the ℝ³ lane ends an open branch at the caller's slab, which is not geometry, so slab-face flushes and slab-corner touches are artefacts of the box
status: closed
opened: 2026-10-02
closed: 2026-12-26
priority: P1
cost: M
branch: ssi/region-bounds-the-search
---


(SSI implementer on PR 3862, building the boundary pass, 2026-10-02.
The finding is designer B's, from the contact fork's first round, "For
the orchestrator": "The ℝ³ lane has the same problem. In
`cylinder_sphere_ssi`, the slab is the caller's box, which is not
geometry, so slab-face flushes and slab-corner touches would be
artefacts of that box. Once the reach is cut to the bounded operand, a
branch meeting the slab is a domain that is too small, and should
refuse as such. This is not a contact.")

## What

The plane × NURBS lane now decides its own domain boundary, the wall's
knot rectangle, before marching (C3, `ssi/boundary.rs`), and its
branches end only at the crossings that pass certifies. The ℝ³ lane
(`cylinder_sphere_ssi`, `idealized_trace_r3`) was outside that design
and keeps the old mechanism, confined to it by type:

- `ssi/march.rs`'s `SlabExit` decides `ssi_branch_open_end` on the
  signed distance to the caller's slab and bisects the crossing with
  `push_boundary` (`SSI_SLAB_BISECTIONS`, a fixed 32);
- `march_both` (ℝ³ only, `LocalSystem<2, 3>`) refuses
  `SsiError::TraceUnresolved` for a short trace with no length (a
  short trace with a length is halved to the fit's samples, PR 4034);
- `BranchEnd::Slab` / `BranchEnd::SlabInBand` label the ends.

The slab is the caller's box, not geometry. A slab face flush with the
locus, or a slab corner the locus touches, reaches the same refusals
the plane × NURBS lane had before the boundary pass (`TraceUnresolved`,
an open-end escalation, the floor), and a slab that clips a branch
(`m5_pr7_ssi.rs`'s `a_clipped_domain_ends_the_branch_on_the_boundary`)
returns that branch cut at a box face the user never named as geometry.

## Open

Whether a branch meeting the slab should refuse as a domain too small
for the intersection (designer B's reading, which retires
`SlabExit`, `push_boundary`, `TraceUnresolved` and the two `Slab` ends
outright and turns the clipped-slab row into a refusal), or the slab
should be cut to the bounded operand's box so that only a genuinely
unbounded pair meets it. Either changes what the ℝ³ door answers for a
clipped slab, which is a decision, not a fix.

## The final chord

`push_boundary` appends the bisected crossing however close it lies to
the last marched state, and drops only an exact duplicate. On the
plane × NURBS lane, a final chord far shorter than the step failed
limb 2 at ε 1e-9 and 1e-12 until `ssi/ends.rs`'s `close_at` let a last
state nearer the crossing than half its step give way to it
(`ssi-final-chord-far-shorter-than-the-step-fails-the-certificate`,
closed with that measurement). A scan of 600 slab shifts on the clipped
north loop did not reproduce it here: the shortest chord it reached was
6.8e-7 m. The scan is recorded in that row. A resolution that keeps
`push_boundary` should give it `close_at`'s rule.

## 2026-10-31: the cylinder pair reads the slab as the region (SECTARMS)

C3's domain rule (`crates/geom-brep/README.md`, ratified on PR 6127 and
fork row 226) settles which slab an unbounded ℝ³ pair meets: the pair's
own ball where its pose proves one, cut by the operation's region (the
ball about the operands' box overlap, padded), which holds every section
point the operation can use. A branch that reaches it ends there, a cut
end, not a refusal. SECTARMS's cylinder × cylinder stage 1 builds that
for the first pair with no bounded side
(`pair_section::cylinders`, `PairPose::domain`): the slab is the cube
of one ball, the pair's own where the region holds it and the region's
otherwise. Either cube is a superset of the pair's ball cut by the
region, not the meet itself, and every cut end lies on the region's
cube. C3's "cut by the region" stays the target; the ruling-sweep stage
(Ev, PR 6137) ends the march at the region's ball. `BranchEnd::Slab` and `SlabInBand` fold into one
`BranchEnd::Cut` (the in-band label had no reader outside `march.rs`),
and the plane × NURBS lane's `Crossings` becomes `BranchEnd::Rim`.

What this row asks stays open for the pairs with a bounded side: their
slab is the bounded operand's ball, which holds the whole section, so a
branch meeting it is the desync `FittedCarrier::component` already
refuses. The slab-face flush and slab-corner touch remain possible on
the region's cube for the cylinder pair; none of the stage's rows
reaches one.

- 2026-12-23 — P1, from P2: the box is not geometry and can
  still cut a branch, so `crates/geom-brep/README.md` C3 states an exception
  to its rule.

## 2026-12-26: C3 decides it (SSI orchestrator)

`crates/geom-brep/README.md` C3 as ratified answers "Open" above: two
analytic surfaces are searched in a ball that holds their whole section
where the pose gives one, cut by the operation's region, and a branch
ends there, on a spline's rectangle, or at a node. So no door takes a box
from its caller. What is left is a build: the domain is derived from the
pose and the region, a pair whose ball holds its section can meet no
boundary at all, and C3's *Not yet* on the caller's box goes with it.

## Closed, 2026-12-26

No door in space takes a box. A search reads the ball its pose gives
(`PairPose::ball`), and `ssi/march.rs` has one exit per case:

- `HeldExit`, for a pair whose own ball holds its section. It has no
  boundary to meet, so its branches cannot end `Cut` by type.
- `BallExit`, for a pair the operation's region cuts (cylinder ×
  cylinder, cone × cylinder, cone × cone).

`SlabExit`, `SlabEnd`, `TraceUnresolved`, `PairPose::domain` and the
carry's desync on a branch that met the box are gone. The cube a search
divides into cells is still there, a hundredth of the radius outside the
ball, and ends no branch. The final chord reads `ends::close_at`.

No production path could meet the box before: the section value marched
over a cube outside its pose's ball. The public doors could, and only
tests called them.

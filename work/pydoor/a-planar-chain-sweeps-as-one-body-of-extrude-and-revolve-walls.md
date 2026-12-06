---
id: a-planar-chain-sweeps-as-one-body-of-extrude-and-revolve-walls
kind: unit
title: sweep: a profile swept along a planar chain of line, arc and corner legs is one body, its walls extrude and revolve walls
status: dispatched
branch: pydoor/chain-sweep
opened: 2026-12-05
priority: P1
cost: H
---


The kernel half of the ruling on PR 8438 (DESIGN `[variables.kinds]`, `Path`).

**What.** The exact path sweep: a validated profile carried along a planar chain of legs. A line leg is an extrude along the section's normal. An arc leg is a partial revolve about the axis through its centre along the path plane's normal, which lies in the section's plane. A corner is a revolve of radius 0 about the axis through the corner point.

**Done when.**
- `sweep` has a door, `path_sweep` or similar, generic over `T: Decide + AtRestPolicy` like `extrude`/`revolve`. It takes a validated profile and a leg list in the section's own coordinates: each leg is a line (length), or an arc/corner (signed turn and the axis in the section plane). It builds ONE body by one Euler construction: one start lamina, then per leg an extrude-style or revolve-style `sweep_loop` from the previous leg's ring, and one end cap. No joint face is minted and nothing is glued.
- The lamina, holes and rim phases that `extrude` and `revolve/partial.rs::build_partial` copy are factored to one home where this door needs them. Do not create a third copy.
- Refusals:
  - an arc or corner whose axis the section crosses refuses with revolve's existing axis-crossing refusals, labelled with the leg;
  - a body whose distant legs collide refuses at the finish's at-rest check (`topo::clearance` / embedding), never silently.
- It returns a keyed record (walls by leg and section run, struts, joint rings, caps), so editor-core can name it.
- The body passes tier 3 at its joints. This is the riskiest part (see below).
- Tests include:
  - an L (line, arc, line) whose volume is checked against Pappus exactly;
  - an S of two arcs;
  - a corner pivot with the section outside the bend, which builds;
  - the same corner with a centred section, which refuses;
  - one row at `Interval` and one at `Sym<Interval>`.
  The legs are built by hand; this unit does not wait on the PATHS open chain.

**Riskiest unknowns** (from the exploration):
- **Cosurface walls across legs.** A section segment perpendicular to the bend axis gives a plane wall on a line leg and a plane annulus on the next arc leg, in one plane; collinear legs and cosurface tori do the same. These would be `MergeableFacesAtRest` unless walls collapse into runs along the path as well as around the section.
- **G1 joint-ring edges.** A plane or cylinder wall meeting a torus wall tangentially, where the transverse `Intersection` rim upgrade does not apply. Say how each such edge is described, and do not invent a band to pass.

**Ground.** LATHE/STRUT's (`crates/sweep`): a crossing; announce it in the PR.

**Tier.** DUAL review, two Opus 5.5 reviewers (Fable unavailable; no second-reviewer experiment row this sitting). Reason: new Euler construction across verbs with at-rest joint semantics, broad impact and hard to change later. Difficulty H.

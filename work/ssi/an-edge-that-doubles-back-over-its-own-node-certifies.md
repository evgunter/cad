---
id: an-edge-that-doubles-back-over-its-own-node-certifies
kind: issue
title: An edge that runs past its end, turns and comes back over it is certified, because no limb asks that the carrier advances
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 11019; main does the same without that PR.

**The fault.** A carrier that starts at its node, runs the wrong way
along the section, turns at a corner and comes back through the node is
certified as an edge from that node. It lies on both surfaces all the
way, so the residual holds, and limb 3 does not ask that it advances.
At a node, `cube_ends` and `kept` (`crates/geom-brep/src/ssi/certify.rs`)
leave out every link inside the node's cube. At an ordinary end with no
node the same carrier is accepted too, so the gap is limb 3's and not
the node rule's.

**Measured**, on described carriers:

| pair | door | ε | accepted overrun |
|---|---|---|---|
| torus and rod | `EdgeCurve::certify` | 1e-6, 1e-9 | 1.5, 20 and 100 ε; at 1000 ε `ContactTurns` refuses |
| torus and rod | `analytic_rung3` alone | 1e-6 / 1e-9 | up to 1e4 ε / 1e5 ε |
| cone and rod | `EdgeCurve::certify` | 1e-6 / 1e-9 | 1000 ε / 1e5 ε |

An end that stops 1.1 ε past its node refuses (PR 10242), so this walks
round that rule.

**Why it is not ranked higher.** No verb makes such a carrier: a march
advances along its section. It has to arrive described or imported. Not
checked: whether a STEP file's spline with a turn in it gets this far.
**Check that first; if it does, a file can bring in an edge that is
certified and wrong, and this row goes up.**

**A cure to weigh.** Ask that the carrier's tangent keeps one sign
against the section's tangent (the cross product of the two gradients)
on every link outside the node's cube, and that inside the cube the
carrier leaves the node once.

Probes: `crates/geom-brep/src/ssi/probe_11019.rs` on the branch
`band/round-rim-corner-review`.

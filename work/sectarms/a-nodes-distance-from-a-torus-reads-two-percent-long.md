---
id: a-nodes-distance-from-a-torus-reads-two-percent-long
kind: issue
title: a node's distance from a torus reads 2% long, so a rim tangent at its start and 0.99 ε off a torus refuses
status: open
priority: P3
cost: E
opened: 2026-12-24
---

Found stretching a row to the band's edge on PR 10279 (closed, not merged;
branch `sectarms/rim-row-distance`), and measured on that branch, whose
`ssi/node.rs` is main's.

## What happens

`neither_side_of_a_partner_splits_from_the_other`
(`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`) stands a
quarter rim's wall off its partner. On the torus, with the wall tangent at
the rim's start and rising to 45° at its end, a uniform 0.98 ε certifies and a
uniform 0.99 ε refuses with
`Escalated { check: TransversalityTube, .. TubeTransversalityStraddle }`, on
either side and at ε 1e-6, 1e-9 and 1e-12. The plane, cylinder, cone and
sphere certify at 0.99 ε, as does the torus where the wall crosses all along,
or stands off toward the far end alone.

## Why

The rim's start is a node of the pair, and the chain may end there only if
the node stands within ε of the partner. `read`
(`crates/geom-brep/src/ssi/node.rs:227`) takes that distance from
`ImplicitForm::ceiling_metres`, which divides `|φ|` by a bound on the form's
radial reach. On this torus that is 1.9% too long even over a box of no
width: at 0.95, 0.97, 0.98 and 0.99 ε it reads 0.968, 0.988, 0.999 and
1.009 ε (measured at ε 1e-9). So the node is read as past ε, the start is
taken for no node, and the slope that vanishes there does not clear.

It refuses, and answers nothing wrong.

## Next

Read a node's distance at the foot, from the form's value and gauge at the
point, as that branch reads a side's (`ImplicitForm::foot_metres` there).
`a-critical-points-value-reads-past-the-band-from-an-upper-bound` is the same
reading's other half.

---
id: a-turned-cuts-arc-a-thousand-long-is-not-known-to-lie-on-the-cut-at-the-finest-band
kind: issue
title: At ε 1e-12 a drum cut 1e-3 off its wall refuses at the tip once turned, because the cut's arc, an ellipse a thousand long, is enclosed to 1.5e-12 and no closer
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

`sweep::all what_a_tilted_cut_leaves_of_a_drums_wall_is_signed_off_the_cut`
(`crates/sweep/tests/a_sliver_between_shared_edges_is_embedded.rs`) cuts the
unit drum at ψ 1e-3 and azimuth 2.2. What the cut leaves is embedded as built
at every ε. Turned 0.7 rad about the axis (2, 3, 6)/7 it refuses at ε 1e-12,
`Uncertified { shared: Vertex, arm: Departure }`, the wall against the cut.

The wall past an arc is signed only where the arc is known to lie on the cut
within ε (`injective::off_carrier`). The arc is an ellipse with a semi-axis of
1,000. As built its frame lies along the axes and rounds little. Turned, its
height off the cut is enclosed to ±1.46e-12 at both arcs. The slope left over
at the tip is 1.3e-15 and concedes nothing.

So the refusal is the rounding of a long ellipse's enclosure against the finest
band, not the wall's shape. A cut leaning less has a longer ellipse, and
refuses sooner.

## Fix

Read the arc's height off the cut from the plane both were made from, or from
the arc's own ends, instead of off a centre a thousand away. Or take tier 3's
decision that the edge lies on both faces, which is within ε already, and hold
the slope's depth against what that leaves.

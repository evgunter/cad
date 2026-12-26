---
id: a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance
kind: issue
title: At a fine tolerance a sound corner at a shallow angle is past the band of its own root
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`not_at_the_found` (`crates/geom-brep/src/curve_pair/pose.rs`) takes a found corner
for a root only where the two are within the band as points. A corner is stored to
the last digit, `u` about 1e-16 m, so at a crossing angle `φ` it is `u/φ` from its own
root. Past the band's escalation that root is named beside the corner
(`Meetings::took_in`), and a caller that excuses corners does not excuse this one.
Where the roots are one touch with an extreme within the zero they do not come here,
so `φ` is about `√(2ε/r)` or more, but for two circles that nearly share a centre: at
ε 1e-9 all twelve below are such a pair.

Joints that `seg` answers clear, that the reader excused before the rule and does not
now, of about 37,000 drawn pairs a tolerance (vertex on both carriers, or up to
0.95 ε off one):

| ε | `seg` answers clear | newly not excused | of those, for this cause |
|---|---|---|---|
| 1e-6 | 22,295 | 3 | 0 |
| 1e-9 | 22,592 | 18 | 12 |
| 1.37e-12 | 20,817 | 234 | 233 |

The others cross between 10.0 ε and 10.4 ε from the corner, at the band's edge.

`seg` has the same limit: on more such corners at 1.37e-12 it answers `Crossing` or
escalates.

**The computed root is much farther off than the true one.** At ε 1.37e-12 the reader
names this corner's root at 1.6e-9 m. It is 1.2e-11 m from the corner, 8.8 ε, and the
other root is 8.5e12 ε off:

```
Arc centre (0, 0) radius 5.868977612054941 from -1 through 1
Arc centre (-1.0336063116511696e-7, -1.362236406536546e-6) radius 5.86897771541573
    from 2.321079534785836e-7 through -0.02154299569356079
```

**Owed:** a reading of whether a corner is at its root that holds at a shallow angle,
with no bare charge for rounding, or a ruling that such corners refuse at a fine
tolerance. The sound arms of `a_leg_folded_back_over_its_neighbour_is_not_the_joint_alone`
and `a_two_leg_loop_that_crosses_beside_each_vertex_is_not_its_vertices_alone`
(`in_one_plane_rows.rs`) let such a corner be named, and take the strict form with it.

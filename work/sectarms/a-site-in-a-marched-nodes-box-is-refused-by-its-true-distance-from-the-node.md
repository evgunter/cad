---
id: a-site-in-a-marched-nodes-box-is-refused-by-its-true-distance-from-the-node
kind: issue
title: A site clear of a node by a millimetre is refused by that distance, because the marched curve's node box reaches it
status: open
opened: 2026-12-24
priority: P3
cost: M
---


## Finding

Found by the review of ONEROUND's rim unit (`oneround/rim-near-a-node`, NOTE 8 of `review/rim-near-a-node/report.md` at `cec7ab90de`), which ran it at `fdb323fd3e`. The unit did not change this door: the head reviewed before gives the same answer, digit for digit, for the rod `5·10⁻⁴` past the rim.

`CarriedSection::site` (`crates/geom-brep/src/pair_section.rs`) refuses a site that is not at a node but lies in the node's own box on the marched curve. The refusal is a `gate_rejection` of `SectionSiteRead::SiteAtNode`, whose margin is the site's distance from the node. That distance is decided. What cannot tell the site's arcs apart is the reach of the box, which is the march's. So the user is offered a size to change that is not in doubt.

**The pose.** `rim_pose(-5e-4, tol)` of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`: a rod of radius `0.2` along `z`, tangent from inside to the cone's side `5·10⁻⁴` inside its base rim.

| ε | What every run reads, both orders, ∪ ∩ − |
|---|---|
| 1e-9 | `Escalated { Coincidence(Section) }`, margin `1.434e-3` m, "past the ambiguity band — a decided sign this decision cannot use" |
| 3e-10, 1e-10 | the march's own fault, at an end pin |

At 1e-8 it refuses so out to `2·10⁻³` inside the rim, and at 1e-7 out to `5·10⁻³`.

**What is owed.** A refusal blames the input only for a size that the input has. Either the box is brought in to where the arcs do not part at the band, or the refusal is told as the kernel's.

**Beside it:** `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md` holds the marched curve's stand-off from its section, which refuses the same bodies at the smaller ε.

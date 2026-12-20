---
id: the-fillet-pick-ranks-candidates-on-the-joints-place-along-its-leg
kind: issue
title: The fillet pick ranks candidates on the joint's place along its leg, which slides with the frame
status: open
opened: 2026-12-12
priority: P2
cost: M
---


`crates/profile/src/fillet_select.rs` `nearest_candidate` and `nearest_joint` rank a corner's surviving fillet candidates (and the anchor-fit refusal's overrun candidates, through `path::arc_fillet::map_refusal`) on sums of their `[incoming, outgoing]` setbacks. On a circular leg a setback is `R·θ`, θ the angle at the leg's centre from the corner to the fillet's centre (`sugar::Leg::fit`): the joint's place along the leg, which slides by the centre's rounding times `R/ρ` (`crates/profile/README.md`, "Enclosing tangency"). Since `oneround/fillet-centre` no verdict of the fillet door reads the joint's place, and fit and reach read the centre; which fillet is built is still a decision that reads it.

By inspection only: the PR 9017 review found no pick that differed across six frames in 9 112 groups where every candidate built (`briefs/fillet-centre-probes/` on `oneround/briefs`). A witness wants two corner-side candidates whose setback sums differ by less than their slide: nested legs at small ρ, far from the origin.

Fix: rank on a quantity read off the centres (the angles, or the centres' places on their offset circles), or show the ranking's order cannot change within the slide.

---
id: two-cones-each-on-the-others-apex-refuse-pinched-wherever-the-region-stands
kind: issue
title: Two cones each holding the other's apex refuse Pinched wherever their region stands, held apexes or not
status: open
opened: 2027-01-01
priority: P3
cost: M
---


Filed by the cone-pairs-own-region unit (`sectcone/cone-pairs-own-region`, PR 12227) in its review fix pass; its review (round one, S8) named the narrowing unscheduled.

## What

Two cones each of whose apexes lies on the other's double cone refuse `SectionError::Pinched { ConeDecision::PartnerApexOnCone }` (`pair_section/cones.rs` `ConeRuledPose::against_cone`, the `(Sign::Zero, Sign::Zero)` arm), before the stance reads the region. That is no apex decision: each apex on the other cone puts the line through both on both cones, a shared ruling, so the section holds a line, and the ruling sweep has no reading of a line the two cones share. The refusal stands wherever the region does, so a pair whose cover holds neither apex (two frusta) refuses it too, where PR 12227 reads a single frustum's virtual apex as `ConeStance::Clear`. No row is known to meet it: P3.

## Done when

Two cones sharing a ruling list it (the line through both apexes, cut by the region) and the rest of their section, or, where the cover holds neither apex and is decided clear of the shared ruling, read the rest as off it; a row holds two frusta on such carriers, on the axes and turned, in both orders, building or refusing by name.

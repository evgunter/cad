---
id: an-apex-nodes-seeds-are-guarded-at-the-marchs-cube-only
kind: issue
title: An apex node's seeds are guarded at the march's own cube, not at the certificate's widest
status: open
opened: 2026-12-18
priority: P3
cost: M
---


Filed from PR 9559's fix pass (branch `sectcone/crossing-tangency`).

The certificate's widest cube about a node (`node_cube_half` at the band's escalation, `ssi/certify.rs` `cube_ends`) is wider than the march's own (`node_cube_half` at the march's tolerance). A count's witness settled between the two lies on every arc ending at the node once the certificate claims its widest cube, and the carry's matching then reads it on two branches' tubes (`CarryError::Desync`, a fault). At a crossing tangency the march now refuses such a seed (`march::NodeCube::guard`, `SsiError::SeedInNode`). No row of a whole section reaches that guard at a crossing since 2027-01-02: the two that did (`a_turned_graze_is_carried_to_its_crossings` and `moved_grazes_and_lobes_are_carried_to_their_crossings`, in `cone_pair_section.rs`) are carried, their witnesses elsewhere since LATHE's PR 12537. What holds the guard is `ssi::march`'s own rows, which hand it a seed.

At a cone's apex the guard stays at the march's own cube (`NodeCube::bare`). Guarding the apex at the certificate's widest turned two apex rows at ε 1e-6 from carried or a typed climb end to `SeedInNode` (probe 50218336119): `a_partner_near_the_critical_tilt_on_an_oblique_axis_is_covered` (the sphere at 0.69, depth `1.4e-2`) and `a_narrow_oblique_cone_against_a_wall_is_carried_at_every_band` (the wall `0.2` about `(1, 1, 1)`, depth `2.2e-2`). No row shows an apex desync yet.

The work: find an apex pose whose witness settles between the two cubes (the graze's motions found the crossing's), and either guard the apex at the certificate's cube with those two rows re-pinned, or make the certificate claim no wider than the march's cube at the apex.

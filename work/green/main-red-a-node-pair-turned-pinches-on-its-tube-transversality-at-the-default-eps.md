---
id: main-red-a-node-pair-turned-pinches-on-its-tube-transversality-at-the-default-eps
kind: issue
title: main red (slow set, default ε): a_node_pair_carries_however_it_is_turned refuses the plane turned 0.7 about (1, 2, 3) as Pinched on SectionLimbRead::TubeTransversality
status: open
opened: 2026-12-27
priority: P1
cost: M
---



Found by the SECTCONE pair's-own-reach lane (PR 11236), whose CI slow set reads `crates/geom-brep/src/pair_section/spline_implicit/` rows because that PR edits `pair_section.rs`.

## What

`geom-brep` `pair_section::spline_implicit::node_rows::a_node_pair_carries_however_it_is_turned` fails at the default ε:

> the plane turned 0.7 about Vec3 { x: 1.0, y: 2.0, z: 3.0 } is read: Pinched { predicate: "geom_brep::SectionLimbRead::TubeTransversality" }

(`node_rows.rs:1370`). It fails so on main `9a2ec50549e` alone (probe 52169765101, branch `sectcone/pair-own-reach-probe16`, slow set, default ε) and on PR 11236's head `d78e30e13ec` with that main merged (CI 52165149232's slow set). It is not this PR's: a spline × implicit pair reads the same ball there as on main. At the least ε the same row is filed apart, with another refusal (`main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon`). Not looked for: which merge turned it, and whether it is the turned-plane pose of `work/sectarms/a-shallow-saddle-by-a-plane-certifies-upright-and-refuses-turned.md` reaching the steep saddle too.

## Done when

The row is green at the default ε on main, or its pose is moved to a row that names its refusal.
